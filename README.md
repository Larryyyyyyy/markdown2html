# Markdown2html

## 项目描述

Markdown2html（[Larryyyyyyy/markdown2html](https://github.com/Larryyyyyyy/markdown2html)） 是武汉大学《编译原理》最后一次选做作业——研究型学习的提交项目，用来诠释一名本科生对这门课程的理解和展现编译原理领域理论和工业的结合。

## 项目结构

`main` 分支：

```
markdown2html/
├── docs/                                  # 研究性学习报告
├── source/                                # 块级文法和行内文法
├── src/                                   # 编译器源码
│   ├── lexer/                             # 词法分析
│   │   ├── block.rs
│   │   ├── inline.rs
│   │   └── mod.rs
│   ├── parser/                            # 语法分析
│   │   ├── block.rs
│   │   ├── inline.rs
│   │   └── mod.rs
│   ├── render/                            # 代码生成
│   │   ├── html.rs
│   │   ├── mod.rs
│   │   └── template.rs
│   ├── transform/                         # AST 中端变换
│   │   ├── mod.rs
│   │   └── passes.rs
│   ├── grammar.rs                         # 语法有关初始定义
│   ├── lib.rs                             # 对外接口
│   └── main.rs                            # 主测试文件
├── tests/                                 # 测试用例
│   ├── commonmark/                        # commonmark 数据集
│   ├── commonmark_spec.rs
│   ├── complex/                           # 包含课程笔记大型 markdown 的测试集
│   ├── complex_spec.rs
│   ├── pulldown/                          # pulldown 数据集
│   ├── pulldown_suite.rs
│   ├── simple/                            # 简易功能测试集
│   └── simple_spec.rs
├── .gitignore
├── Cargo.lock
├── Cargo.toml
└── README.md                              # 本文件
```

## 运行说明

以下操作基于 `Ubuntu 26.04 LTS`，可以完全展示本项目的功能。

**环境构建**

```shell
sudo apt update
sudo apt install build-essential curl
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

**项目部署**

获取本项目，这里选择 `main` 分支：

```shell
git clone https://github.com/Larryyyyyyy/markdown2html.git
```

**基本功能**

```shell
cd markdown2html
cargo run                           # 执行 main.rs 内的主函数功能, 将在根目录生成 test_output.html
cargo test --test commonmark_spec   # 执行 commonmark 测试, 将在控制台输出测试点通过信息和部分错误测试点详情
cargo test --test complex_spec      # 执行 complex 测试, 将在测试点所在目录生成目标 html
cargo test --test pulldown_suite    # 执行 pulldown 测试, 将在控制台输出通过情况
cargo test --test simple_spec       # 执行 simple 测试, 将在测试点所在目录生成目标 html
```
