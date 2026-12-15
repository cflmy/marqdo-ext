---
import:
  foreign_tools: "@foreign"
---

# @exec replay-compare

## main

`params()`

离线比较调用方传入的记录列表，定位首个差异，不重新执行外部操作。

**甲 = [{channel: "eval", value: 3}, {channel: "get", value: 2}]**

**一样 = foreign_tools.比较记录(甲, 甲)**

**改值 = foreign_tools.比较记录(甲, [{channel: "eval", value: 3}, {channel: "get", value: 9}])**

**缺项 = foreign_tools.比较记录(甲, [{channel: "eval", value: 3}])**

**首差 = foreign_tools.比较记录([{value: 1}], [{value: 2}])**

**两个空 = foreign_tools.比较记录([], [])**

`return {same_ok: 一样.ok, same_index: 一样.index, changed_ok: 改值.ok, changed_index: 改值.index, changed_expected: 改值.expected, changed_observed: 改值.observed, missing_ok: 缺项.ok, missing_index: 缺项.index, missing_expected: 缺项.expected, missing_observed: 缺项.observed, first_ok: 首差.ok, first_index: 首差.index, first_expected: 首差.expected, first_observed: 首差.observed, empty_ok: 两个空.ok, empty_index: 两个空.index}`
