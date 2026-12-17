---
import:
  q: "@quantum"
---

# @exec quantum_test

## main

**s0 = q.零态(2).value**

**s1 = q.门H(s0, 0).value**

**bell = q.受控非门(s1, 0, 1).value**

**p = q.测量概率(bell).value**

**p00 = map.get(p, "00")**

**p01 = map.get(p, "01")**

**p10 = map.get(p, "10")**

**p11 = map.get(p, "11")**

**bell准 = (p00 > 0.499999 and p00 < 0.500001) and (p11 > 0.499999 and p11 < 0.500001) and (p01 < 0.000001) and (p10 < 0.000001)**

**单X = q.测量概率(q.门X(q.零态(1).value, 0).value).value**

**相位翻转 = q.测量概率(q.门H(q.门Z(q.门H(q.零态(1).value, 0).value, 0).value, 0).value).value**

**未归一 = q.校验归一化({qubits: 1, amplitudes: [q.复数(1.0, 0.0), q.复数(1.0, 0.0)]})**

**同位CNOT = q.受控非门(s0, 0, 0)**

**越界位 = q.门H(s0, 2)**

`return {bell准: bell准, x得1: map.get(单X, "1") > 0.999999, hzh得1: map.get(相位翻转, "1") > 0.999999, 未归一码: 未归一.code, 同位码: 同位CNOT.code, 越界码: 越界位.code}`
