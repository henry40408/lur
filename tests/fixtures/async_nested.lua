-- A task that waits on tasks of its own. With --max-concurrency 1 the inner task
-- can run only once its parent has given up its slot while it waits.
local r = lur.async.all({
	function()
		return lur.async.all({ function() return "inner" end })
	end,
})
lur.stdout.write(r[1][1])
