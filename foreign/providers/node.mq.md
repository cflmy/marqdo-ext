# Provider：Node.js

## @knowledge 适用范围

CLI 内置 `javascript` Provider，接受 `javascript`、`js`、`node`、`nodejs` 标签，
在 `PATH` 中查找 `node`。现代 Node 会按文件内容做模块语法检测，ESM `import` 与
CommonJS `require` 均可使用。

## @knowledge 检查解释器

```sh
node --version
```

## @knowledge 类型化调用

stdout 必须恰好一个 wire 值，日志写入 stderr：

```javascript
let input = "";
process.stdin.on("data", (chunk) => { input += chunk; });
process.stdin.on("end", () => {
  const envelope = JSON.parse(input);
  const n = Number(envelope.input.entries.n.decimal);
  process.stdout.write(JSON.stringify({ type: "int", decimal: String(n * 2) }));
});
```

## @knowledge 原始运行

命令行工具的原始输出直接由 `运行` 返回，不要猜测其中哪一段是返回值：

```javascript
process.stdout.write("node-ok");
```

## @knowledge 常见失败

- `kernel.unavailable`：未安装 Node 或 `node` 不在 PATH。
- `foreign.failure`：非零退出、stdout 污染或输出不是合法 wire 值。
- Node 的未捕获异常会写入 stderr 并返回非零退出码，保留原始 stderr 再诊断。
