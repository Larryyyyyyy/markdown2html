Windows 风格的反斜杠相对路径会自动规范化为 POSIX 路径：![架构示意图](.\pictures\a.png) 和 ![带标题的深层路径](assets\diagrams\ast.png "AST 结构图")。

外部 URL 则原样保留，不画蛇添足：![远程头像](https://example.com/static/logo.png?size=128&fmt=png)。

支持链接内嵌图片（点图片跳官网）：[![pic](a.png)](https://b.com)，这和禁止链接嵌套链接可不一样！

当 alt 文本里混入格式标记时，应该正确提取纯文本：![这是一张 **极其重要** 且 *斜体* 还有 `inline_code` 与 [内嵌文字](https://example.com) 的配图](https://example.com/complex.png)。
