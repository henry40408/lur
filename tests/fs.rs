use std::fs;
use std::sync::Arc;

use lur::policy::Policy;
use lur::runtime::{Runtime, RuntimeConfig};

fn runtime_with(policy: Policy) -> Runtime {
    Runtime::with_config(RuntimeConfig {
        policy: Arc::new(policy),
        ..Default::default()
    })
    .expect("runtime builds")
}

/// A Lua string literal for a path (temp paths have no special chars).
fn lit(p: &std::path::Path) -> String {
    format!("{:?}", p.to_str().unwrap())
}

#[test]
fn fs_read_returns_bytes_of_a_granted_file() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("data.txt");
    fs::write(&f, b"contents").unwrap();

    let rt = runtime_with(Policy::from_roots(&[dir.path().to_path_buf()], &[]).unwrap());
    rt.run(&format!(
        "assert(lur.fs.read({}) == 'contents', 'read content')",
        lit(&f)
    ))
    .expect("granted read works");
}

#[test]
fn fs_read_is_denied_outside_the_allowlist() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("data.txt");
    fs::write(&f, b"x").unwrap();

    let rt = runtime_with(Policy::strict());
    assert!(
        rt.run(&format!("lur.fs.read({})", lit(&f))).is_err(),
        "ungranted read must error"
    );
}

#[test]
fn fs_write_creates_a_file_in_a_granted_dir() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("out.txt");

    let rt = runtime_with(Policy::from_roots(&[], &[dir.path().to_path_buf()]).unwrap());
    rt.run(&format!("lur.fs.write({}, 'written')", lit(&f)))
        .expect("granted write works");
    assert_eq!(fs::read(&f).unwrap(), b"written");
}

#[test]
fn fs_write_is_denied_with_only_read_grant() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("out.txt");

    // Read and write allowlists are separate.
    let rt = runtime_with(Policy::from_roots(&[dir.path().to_path_buf()], &[]).unwrap());
    assert!(
        rt.run(&format!("lur.fs.write({}, 'x')", lit(&f))).is_err(),
        "write with only a read grant must error"
    );
    assert!(!f.exists(), "denied write must not create the file");
}

/// `lur.fs` is for regular files. Opening a FIFO waits for its other end and reading a device
/// like `/dev/zero` never ends, and neither wait can be cut short by `--timeout`.
#[cfg(unix)]
mod special_files {
    use std::path::{Path, PathBuf};

    use super::*;

    fn make_fifo(path: &Path) {
        let status = std::process::Command::new("mkfifo")
            .arg(path)
            .status()
            .expect("mkfifo runs");
        assert!(status.success(), "mkfifo");
    }

    fn error_of(rt: &Runtime, source: &str) -> String {
        match rt.run(source) {
            Ok(()) => panic!("expected an error from: {source}"),
            Err(e) => e.to_string(),
        }
    }

    #[test]
    fn reading_a_fifo_is_refused_instead_of_waiting_for_a_writer() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("pipe");
        make_fifo(&fifo);

        let rt = runtime_with(Policy::from_roots(&[dir.path().to_path_buf()], &[]).unwrap());
        let message = error_of(&rt, &format!("lur.fs.read({})", lit(&fifo)));
        assert!(message.contains("not a regular file"), "{message}");
    }

    #[test]
    fn writing_a_fifo_is_refused_instead_of_waiting_for_a_reader() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("pipe");
        make_fifo(&fifo);
        let rt = runtime_with(Policy::from_roots(&[], &[dir.path().to_path_buf()]).unwrap());

        // No reader: the open itself would wait.
        let without_reader = error_of(&rt, &format!("lur.fs.write({}, 'x')", lit(&fifo)));
        assert!(without_reader.contains("lur.fs.write"), "{without_reader}");

        // A reader: the open succeeds, and the write would wait once the pipe is full.
        use std::os::unix::fs::OpenOptionsExt;
        let _reader = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32)
            .open(&fifo)
            .unwrap();
        let with_reader = error_of(&rt, &format!("lur.fs.write({}, 'x')", lit(&fifo)));
        assert!(with_reader.contains("not a regular file"), "{with_reader}");
    }

    #[test]
    fn reading_a_device_is_refused_instead_of_reading_forever() {
        let rt = runtime_with(Policy::from_roots(&[PathBuf::from("/dev/zero")], &[]).unwrap());
        let message = error_of(&rt, "lur.fs.read('/dev/zero')");
        assert!(message.contains("not a regular file"), "{message}");
    }

    #[test]
    fn reading_a_directory_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let rt = runtime_with(Policy::from_roots(&[dir.path().to_path_buf()], &[]).unwrap());
        let message = error_of(&rt, &format!("lur.fs.read({})", lit(dir.path())));
        assert!(message.contains("not a regular file"), "{message}");
    }

    #[test]
    fn a_character_device_can_still_be_written() {
        let rt = runtime_with(Policy::from_roots(&[], &[PathBuf::from("/dev/null")]).unwrap());
        rt.run("lur.fs.write('/dev/null', 'discarded')")
            .expect("writing /dev/null works");
    }

    /// The non-blocking open must not carry over to the write: a terminal honours it and would
    /// fail partway through.
    #[test]
    fn a_large_write_to_a_terminal_completes() {
        use std::io::Read;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::OpenOptionsExt;

        use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
        const LEN: usize = 1 << 16;

        let controller = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
        grantpt(&controller).unwrap();
        unlockpt(&controller).unwrap();
        let name = ptsname(&controller, Vec::new()).unwrap();
        let terminal = PathBuf::from(std::ffi::OsStr::from_bytes(name.to_bytes()));
        // Held open so that the end of the script's write is not the end of the terminal.
        let _held = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(rustix::fs::OFlags::NOCTTY.bits() as i32)
            .open(&terminal)
            .unwrap();
        let drain = std::thread::spawn(move || {
            let mut controller = std::fs::File::from(controller);
            let mut buffer = [0; 4096];
            let mut seen = 0;
            while seen < LEN {
                seen += controller.read(&mut buffer).expect("terminal output");
            }
        });

        let rt = runtime_with(Policy::from_roots(&[], std::slice::from_ref(&terminal)).unwrap());
        rt.run(&format!(
            "lur.fs.write({}, string.rep('x', {LEN}))",
            lit(&terminal)
        ))
        .expect("the whole write goes through");
        drain.join().unwrap();
    }

    #[test]
    fn a_file_larger_than_the_memory_limit_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let big = dir.path().join("big");
        // Sparse: no disk is used and nothing is read.
        std::fs::File::create(&big)
            .unwrap()
            .set_len(1 << 40)
            .unwrap();

        let rt = Runtime::with_config(RuntimeConfig {
            policy: Arc::new(Policy::from_roots(&[dir.path().to_path_buf()], &[]).unwrap()),
            memory_limit: 64 << 20,
            ..Default::default()
        })
        .unwrap();
        let message = error_of(&rt, &format!("lur.fs.read({})", lit(&big)));
        assert!(message.contains("memory limit"), "{message}");
    }

    #[test]
    fn a_file_within_the_memory_limit_is_read_whole() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("data");
        std::fs::write(&f, vec![b'x'; 1 << 20]).unwrap();

        let rt = Runtime::with_config(RuntimeConfig {
            policy: Arc::new(Policy::from_roots(&[dir.path().to_path_buf()], &[]).unwrap()),
            memory_limit: 64 << 20,
            ..Default::default()
        })
        .unwrap();
        rt.run(&format!("assert(#lur.fs.read({}) == {})", lit(&f), 1 << 20))
            .expect("a file under the limit reads");
    }
}
