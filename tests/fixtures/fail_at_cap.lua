-- Helpers that use up the memory cap and then have Luau allocate for a coroutine
-- other than the running one, e.g. to reset one that grew deep, which moves its
-- stack and call frames into smaller blocks. Tests append what to call.
local function noop() end

local kept = table.create(20000)

-- Uses up the memory cap; what it allocates stays alive.
local function fill()
  local n, size = 0, 0
  local function buffers()
    while true do
      local b = buffer.create(size)
      n += 1
      kept[n] = b
    end
  end
  local function coroutines()
    while true do
      local c = coroutine.create(noop)
      n += 1
      kept[n] = c
    end
  end
  for _, s in { 65536, 8192, 1100 } do
    size = s
    pcall(buffers)
  end
  -- Coroutines take blocks of the sizes a reset asks for.
  for _ = 1, 50 do
    pcall(coroutines)
  end
end

local function exhaust()
  fill()
  error("done")
end

local function deep(depth, last)
  if depth < 100 then
    return deep(depth + 1, last) + 0
  end
  return last()
end

local function park()
  lur.async.sleep(60000)
  return 0
end

local function exhaust_soon()
  lur.async.sleep(10)
  exhaust()
end

local function fill_soon()
  lur.async.sleep(10)
  fill()
end

local function close_grown()
  local co = coroutine.create(function()
    deep(0, coroutine.yield)
  end)
  coroutine.resume(co)
  fill()
  return coroutine.close(co)
end

-- What the resume reports when the coroutine waits for a host call: it is cancelled.
-- Held in the chunk, so comparing with it allocates nothing at the cap.
local WAIT_MESSAGE =
  "a lur call that waits cannot run inside a coroutine made by coroutine.create or coroutine.wrap; call it from the script or a lur.async task"

-- Resumes a coroutine, grown deep, that waits for a host call once the cap is used
-- up. Returns the resume's results.
local function wait_grown()
  local co = coroutine.create(function()
    deep(0, function()
      fill()
      lur.async.sleep(10)
    end)
  end)
  return coroutine.resume(co)
end

local function grow_stack(...)
  return grow_stack(1, ...)
end

local function grow_calls(...)
  return grow_calls(...) + 0
end

-- Looks into coroutines whose growth the cap refused, many shapes of them so
-- that some stopped with their stack full.
local function inspect_full()
  local args = table.create(300, 0)
  local cos = {}
  for k = 0, 120 do
    for _, body in { grow_stack, grow_calls } do
      table.insert(cos, coroutine.create(function()
        body(table.unpack(args, 1, k))
      end))
    end
  end
  fill()
  for _, co in cos do
    coroutine.resume(co)
    debug.info(co, 1, "f")
  end
end

-- Returns why the resume past the C stack limit failed.
local function nest_too_deep()
  local chain = table.create(250)
  local refused
  local function step(i)
    local ok, why = coroutine.resume(chain[i + 1], i + 1)
    if not ok then
      refused = why
    end
  end
  for i = 1, 250 do
    chain[i] = coroutine.create(step)
  end
  fill()
  -- Strings of the size of the message take what blocks are left for it. The
  -- collector keeps freeing some, hence the rounds.
  local n = #kept
  local function strings()
    while true do
      local s = string.format("%016d", n)
      n += 1
      kept[n] = s
    end
  end
  for _ = 1, 50 do
    pcall(strings)
  end
  coroutine.resume(chain[1], 1)
  return refused
end
