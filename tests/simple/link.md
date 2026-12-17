这是一个普通外链：[Rust 官网](https://www.rust-lang.org)，以及一个裸路径相对链接：[编译器说明](docs/compiler/intro.md)。

支持用尖括号包裹含空格或特殊字符的地址：[带尖括号的链接](<https://example.com/hello world?q=1&b=2>)。

URL 里出现平衡括号也要正常吞下：[维基百科消歧页](https://en.wikipedia.org/wiki/Compiler_(disambiguation))，顺便带上可选标题：[悬停看彩蛋](https://example.com "别看了，这里没有彩蛋")，也支持[单引号标题](https://example.com '单引号也算')。

链接优先级必须高于强调：*[link](url*text)* 里的星号在括号中，外层斜体不能半路截胡。

括号隔离防止交叉标签：[a *b](url) c* 里的星号跨过了方括号边界，绝对不能生成交错的 `<a>` 和 `<em>` 标签。

禁止链接内嵌链接：[outer [inner](u1)](u2) 应该只让内层成为链接，外层方括号自动退化为普通文本。
