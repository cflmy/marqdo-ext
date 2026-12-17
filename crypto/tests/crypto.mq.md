---
import:
  crypto: "@crypto"
---

# @exec crypto_test

## main

**空 = crypto.sha256("")**

**abc = crypto.sha256("abc")**

**二进制 = crypto.sha256字节([0, 255, 128])**

**hmac1 = crypto.hmac_sha256("key", "The quick brown fox jumps over the lazy dog")**

**hmac_rfc2 = crypto.hmac_sha256("Jefe", "what do ya want for nothing?")**

**长密钥 = crypto.hmac_sha256("0123456789012345678901234567890123456789012345678901234567890123456789", "msg")**

**常时真 = crypto.常时比较(hmac1.value, "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8")**

**常时假 = crypto.常时比较(hmac1.value, "0000000000000000000000000000000000000000000000000000000000000000")**

**非法输入 = crypto.sha256(123)**

**非法字节 = crypto.sha256字节([0, 256])**

`return {空: 空.value, abc: abc.value, 二进制十六: crypto.字节转十六进制(二进制.value), hmac1: hmac1.value, hmac_rfc2: hmac_rfc2.value, 长密钥: 长密钥.value, 常时: [常时真, 常时假], 非法输入码: 非法输入.code, 非法字节码: 非法字节.code}`
