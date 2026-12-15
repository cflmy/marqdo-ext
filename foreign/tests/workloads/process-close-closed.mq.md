# @exec process-close-closed

## main

`params()`

已关闭的进程任务句柄不能再次关闭。

**启动 = resource.request("process.spawn", ["__PYTHON__", ["tasks/sleep.py", "0"], {"timeout_ms": 5000}])**

**等待 = resource.request("process.wait", [启动.value])**

**关闭 = resource.request("process.close", [启动.value])**

**再关闭 = resource.request("process.close", [启动.value])**

`return {closed: 关闭.ok, again: 再关闭.ok}`
