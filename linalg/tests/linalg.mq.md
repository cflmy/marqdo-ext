---
import:
  la: "@linalg"
---

# @exec linalg_test

## main

**A = [[2, 1], [1, 3]]**

**b = [5, 5]**

**lu = la.LU分解(A)**

**pa = la.矩阵乘(lu.value.P, A).value**

**lu乘 = la.矩阵乘(lu.value.L, lu.value.U).value**

**lu残差 = la.最大范数差(pa, lu乘).value < 0.000000000001**

**det准 = la.绝对值(lu.value.det - 5.0) < 0.000000000001**

**解 = la.用LU求解(lu.value, b)**

**x0准 = la.绝对值(解.value[0] - 2.0) < 0.000000000001**

**x1准 = la.绝对值(解.value[1] - 1.0) < 0.000000000001**

**ax = la.矩阵向量乘(A, 解.value).value**

**解残差 = la.绝对值(ax[0] - 5.0) + la.绝对值(ax[1] - 5.0) < 0.000000000001**

**qr = la.QR分解(A)**

**qr乘 = la.矩阵乘(qr.value.Q, qr.value.R).value**

**qr残差 = la.最大范数差(A, qr乘).value < 0.000000000001**

**qtq = la.矩阵乘(la.转置(qr.value.Q).value, qr.value.Q).value**

**正交残差 = la.最大范数差(qtq, la.单位矩阵(2)).value < 0.000000000001**

**奇异 = la.LU分解([[1, 2], [2, 4]])**

**非方 = la.LU分解([[1, 2, 3], [4, 5, 6]])**

**维错 = la.矩阵乘([[1, 2]], [[1, 2]])**

`return {lu残差: lu残差, det准: det准, x0准: x0准, x1准: x1准, 解残差: 解残差, qr残差: qr残差, 正交残差: 正交残差, 奇异码: 奇异.code, 非方码: 非方.code, 维错码: 维错.code}`
