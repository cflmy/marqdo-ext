---
import:
  ai: "@ai"
---

# @exec procurement

本示例使用合成供应商数据，不发起采购、不发送外部订单。价格用整数元；日期用
YYYYMMDD 形式的整数由调用者提供，避免依赖运行当天日期。已过期材料、预算上限
与独立核验标志都由程序确定性检查；模型只判断材料文字是否描述了所需资质。

## 预算筛选

`params(供应商, 预算, 今天)`

**候选 = []**

**排除 = []**

**下标 = 0**

`while 下标 < 长度(供应商)`

**项 = 供应商[下标]**

`if 类型(项["price"]) == "Int" and 项["price"] >= 0 and 项["price"] <= 预算`

`if 项["expires_on"] >= 今天`

**候选 = list.append(候选, 项)**

`else`
`if true`

**排除 = list.append(排除, {"supplier_id": 项["id"], "reason": "材料已过期"})**

`end`
`end`
`else`
`if true`

**排除 = list.append(排除, {"supplier_id": 项["id"], "reason": "超出预算"})**

`end`
`end`
**下标 = 下标 + 1**

`end`
`return {"candidates": 候选, "excluded": 排除}`

## 编号列表

`params(候选)`

**结果 = []**

**下标 = 0**

`while 下标 < 长度(候选)`

**结果 = list.append(结果, 候选[下标]["id"])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 证据编号列表

`params(候选)`

**结果 = []**

**下标 = 0**

`while 下标 < 长度(候选)`

**材料 = 候选[下标]["materials"]**

**位置 = 0**

`while 位置 < 长度(材料)`

**结果 = list.append(结果, 材料[位置]["evidence_id"])**

**位置 = 位置 + 1**

`end`
**下标 = 下标 + 1**

`end`
`return 结果`

## 资质判断上下文

`params()`

`return [{"kind": "rule", "text": "只能返回给定供应商编号与给定证据编号。"}, {"kind": "rule", "text": "独立核验标志由可信输入提供，模型不得创建或修改。"}, {"kind": "rule", "text": "无法确定时返回 unknown，并指出资料不足。"}, {"kind": "knowledge", "text": "材料描述的资质要求由模型理解；判断不等于真实性核验。", "source": {"label": "资质判断标准"}}]`

## 模型输入

`params(候选)`

**结果 = []**

**下标 = 0**

`while 下标 < 长度(候选)`

**项 = 候选[下标]**

**结果 = list.append(结果, {"supplier_id": 项["id"], "materials": 项["materials"]})**

**下标 = 下标 + 1**

`end`
`return {"candidates": 结果}`

## 判断契约

`params(候选)`

**编号 = 编号列表(候选)**

**证据 = 证据编号列表(候选)**

**评估项 = {"type": "object", "properties": {"supplier_id": {"type": "string", "enum": 编号}, "assessment": {"type": "string", "enum": ["match", "mismatch", "unknown"]}, "evidence_ids": {"type": "array", "items": {"type": "string", "enum": 证据}, "maxItems": 8}, "reason": {"type": "string", "maxLength": 300}}, "required": ["supplier_id", "assessment", "evidence_ids", "reason"], "additionalProperties": false}**

`return {"type": "object", "properties": {"assessments": {"type": "array", "items": 评估项, "minItems": 长度(编号), "maxItems": 长度(编号)}}, "required": ["assessments"], "additionalProperties": false}`

## 查找供应商

`params(候选, 编号)`

**下标 = 0**

`while 下标 < 长度(候选)`

`if 候选[下标]["id"] == 编号`

`return {"ok": true, "value": 候选[下标]}`

`end`
**下标 = 下标 + 1**

`end`
`return {"ok": false, "code": "ai.output_invalid", "message": "模型返回未知供应商编号"}`

## 查找判断

`params(判断, 编号)`

**下标 = 0**

`while 下标 < 长度(判断)`

`if 判断[下标]["supplier_id"] == 编号`

`return {"ok": true, "value": 判断[下标]}`

`end`
**下标 = 下标 + 1**

`end`
`return {"ok": false, "code": "ai.output_invalid", "message": "模型遗漏供应商判断"}`

## 校验判断

`params(候选, 判断)`

**编号 = 编号列表(候选)**

`if 长度(判断) != 长度(编号)`

`return {"ok": false, "code": "ai.output_invalid", "message": "模型判断数量与候选不一致"}`

`end`
**下标 = 0**

`while 下标 < 长度(编号)`

**查找 = 查找判断(判断, 编号[下标])**

`if not 查找.ok`

`return 查找`

`end`
**位置 = 下标 + 1**

`while 位置 < 长度(判断)`

`if 判断[位置]["supplier_id"] == 编号[下标]`

`return {"ok": false, "code": "ai.output_invalid", "message": "模型判断供应商编号重复"}`

`end`
**位置 = 位置 + 1**

`end`
**下标 = 下标 + 1**

`end`
`return {"ok": true}`

## 整理建议

`params(候选, 判断)`

**推荐 = []**

**待核验 = []**

**排除 = []**

**下标 = 0**

`while 下标 < 长度(候选)`

**项 = 候选[下标]**

**查找 = 查找判断(判断, 项["id"])**

`if not 查找.ok`

`return 查找`

`end`
**结论 = 查找.value["assessment"]**

`if 结论 == "match"`

`if 项["verified"]`

**推荐 = list.append(推荐, 项["id"])**

`else`
`if true`

**待核验 = list.append(待核验, {"supplier_id": 项["id"], "reason": "材料匹配但缺少独立核验"})**

`end`
`end`
`else`
`if 结论 == "mismatch"`

**排除 = list.append(排除, {"supplier_id": 项["id"], "reason": "材料不匹配"})**

`else`
`if true`

**待核验 = list.append(待核验, {"supplier_id": 项["id"], "reason": "无法确定，需要人工资质判断"})**

`end`
`end`
`end`
**下标 = 下标 + 1**

`end`
`return {"ok": true, "value": {"recommended": 推荐, "pending": 待核验, "excluded": 排除, "requires_human_approval": true}}`

## evaluate_suppliers

`params(供应商, 预算, 今天, 选项)`

确定性筛选、一次有限模型判断、程序领域校验与整理；不发起采购。

**筛选 = 预算筛选(供应商, 预算, 今天)**

**候选 = 筛选["candidates"]**

**筛选排除 = 筛选["excluded"]**

`if 长度(候选) == 0`

`return {"ok": true, "value": {"recommended": [], "pending": [], "excluded": 筛选排除, "requires_human_approval": true}}`

`end`
**判断 = ai.infer(资质判断上下文(), 模型输入(候选), 判断契约(候选), 选项)**

`if not 判断.ok`

`return 判断`

`end`
**检查 = 校验判断(候选, 判断.value["assessments"])**

`if not 检查.ok`

`return 检查`

`end`
**整理 = 整理建议(候选, 判断.value["assessments"])**

**排除全部 = list.concat(筛选排除, 整理.value["excluded"])**

**结果 = map.set(整理.value, "excluded", 排除全部)**

**结果 = map.set(结果, "meta", 判断.meta)**

`return {"ok": true, "value": 结果}`

## demo

`params(选项)`

合成数据演示：预算 100 元、固定测试日期 20261129；不发起采购。

**供应商 = [{"id": "A", "price": 80, "expires_on": 20270101, "verified": true, "materials": [{"evidence_id": "e1", "text": "提供完整资质说明与有效期"}]}, {"id": "B", "price": 120, "expires_on": 20270101, "verified": true, "materials": [{"evidence_id": "e2", "text": "提供完整资质说明"}]}, {"id": "C", "price": 60, "expires_on": 20260101, "verified": true, "materials": [{"evidence_id": "e3", "text": "材料已过期"}]}, {"id": "D", "price": 70, "expires_on": 20270101, "verified": false, "materials": [{"evidence_id": "e4", "text": "声称拥有资质，但缺少可靠核验"}]}, {"id": "E", "price": 90, "expires_on": 20270101, "verified": true, "materials": [{"evidence_id": "e5", "text": "资质描述模糊，无法判断是否符合"}]}]**

`return evaluate_suppliers(供应商, 100, 20261129, 选项)`
