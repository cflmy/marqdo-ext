# @exec process-parallel

## main

`params()`

仅启动两个独立程序任务，由调用方明确并发边界；子进程通过标记文件互相确认同时运行。

**一 = resource.request("process.spawn", ["__PYTHON__", ["tasks/coord.py", "process-a.marker", "process-b.marker"], {"timeout_ms": 30000}])**

**二 = resource.request("process.spawn", ["__PYTHON__", ["tasks/coord.py", "process-b.marker", "process-a.marker"], {"timeout_ms": 30000}])**

**等一 = resource.request("process.wait", [一.value, {"timeout_ms": 10000}])**

**等二 = resource.request("process.wait", [二.value, {"timeout_ms": 10000}])**

**关一 = resource.request("process.close", [一.value])**

**关二 = resource.request("process.close", [二.value])**

`return {start1: 一.ok, start2: 二.ok, wait1: 等一.ok, wait2: 等二.ok, out1: 等一.value.stdout, out2: 等二.value.stdout, close1: 关一.ok, close2: 关二.ok}`
