# @exec process-wait-cancel

## main

`params()`

等待预算到期后任务仍在运行；取消会终止进程组，close 释放任务句柄。

**启动 = resource.request("process.spawn", ["__PYTHON__", ["tasks/sleep.py", "5"], {"timeout_ms": 30000}])**

**等待 = resource.request("process.wait", [启动.value, {"timeout_ms": 150}])**

**运行状态 = resource.request("process.status", [启动.value])**

**取消 = resource.request("process.cancel", [启动.value])**

**终态 = resource.request("process.status", [启动.value])**

**关闭 = resource.request("process.close", [启动.value])**

`return {started: 启动.ok, wait_ok: 等待.ok, wait_code: 等待.code, running_state: 运行状态.value.state, canceled_ok: 取消.ok, canceled: 取消.value.canceled, final_state: 终态.value.state, closed: 关闭.ok}`
