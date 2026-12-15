use std::env;
use std::fs;

const DEFAULT_SAMPLE: &str = r#"
# 5.语法制导的翻译

最通用的语法制导翻译的方法是先通过构造一棵语法分析树，然后通过访问这棵树的各个结点来计算结点的属性值。在很多情况下，翻译可以在语法扫描分析期间完成，不需要构造出明确的语法分析树。

语法制导翻译主要有两类：

- L 属性翻译（从左到右）：可以在语法分析过程中完成的翻译方案。
- S 属性翻译（综合）：可以很容易与自底向上语法分析过程联系起来。

## 5.1语法制导定义

**语法制导定义（Syntax-Directed Definition，SDD）**是一个**上下文无关文法（Context-Free Grammar，CFG）**和属性及规则的结合。属性和文法符号相关联，而规则和产生式相关联。

如果$X$是一个符号而$a$是$X$的一个属性，那么我们用$X.a$表示$a$在某个标号为$X$的分析树结点上的值。

### 5.1.1继承属性与综合属性

处理非终结符的两种属性：

- **综合属性（synthesized attribute）**

  在分析树结点$N$上的非终结符$A$的综合属性是由$N$上的产生式所关联的语义规则来定义的。

  这个产生式的头部一定是$A$，结点$N$上的综合属性只能通过$N$的子结点或$N$本身的属性值来定义。

- **继承属性（inherited attribute）**

  在分析树结点$N$上的非终结符$B$的继承属性是由$N$的父结点上的产生式所关联的语义规则来定义的。

  这个产生式的体中必然包含符号$B$，结点$N$上的继承属性只能通过$N$的父结点、$N$本身和$N$的兄弟结点上的属性来定义。

虽然不允许结点$N$的继承属性通过子结点上的属性来定义，但可以通过结点本身的继承属性定义综合属性。另外，终结符可以由综合属性，但不能有继承属性，它的属性值是由词法分析器提供的词法值，SDD中没有计算终结符的属性值的语义规则。

>  [!tip]
>
> 比如有一个简单的加乘计算器。
>
> | 编号 | 产生式                | 语义规则                      |
> | ---- | --------------------- | ----------------------------- |
> | 1    | $L\to E\textbf{n}$    | $L.val=E.val$                 |
> | 2    | $E\to E_1+T$          | $E.val=E_1.val+T.val$         |
> | 3    | $E\to T$              | $E.val=T.val$                 |
> | 4    | $T\to T_1∗F$          | $T.val=T_1.val\times F.val$   |
> | 5    | $T\to F$              | $T.val = F.val$               |
> | 6    | $F\to(E)$             | $F.val = E.val$               |
> | 7    | $F\to \textbf{digit}$ | $F.val=\textbf{digit}.lexval$ |
>
> - 产生式1设置了整个表达式的值。
> - 产生式2的值由它的两个子结点的值求和得来。
> - 产生式4的值由它的两个子结点的值求积得来。
> - 产生式7的值由词法单元返回的数值得来。
>
> 这个只包含综合属性的SDD被称作**S属性（S-attribute）SDD**，它的头部的非终结符的值都由产生式的体的属性值计算得来。

一个没有副作用的SDD也被称为**属性文法（attribute grammar）**，一个属性文法的规则仅仅通过其他属性值和常量值来定义一个属性值。

### 5.1.2在语法分析树的结点上对SDD求值

在语法分析器上进行求值有助于将SDD翻译方案可视化，虽然实际上不需要构建语法分析树。

在应用一个SDD规则之前首先构造出一棵语法分析树，并用这些规则对树上的各个结点上的所有属性进行求值。

一个显示了各个属性值的语法分析树称作**注释语法分析树（annotated parse tree）**。

> [!tip]
>
> ![image-20261103164631519](.\pictures\image-20261103164631519.png)

在对某个结点的属性进行求值之前，需要先求出这个属性所依赖的所有属性值。

对于综合属性，可以按照任何自底向上的书序计算属性值。

对于由综合属性和继承属性的SDD，不能保证有一个顺序来对各个结点上的属性进行求值。比如产生式$A\to B$，语义规则为
$$
A.s=B.i\\
B.i=A.s+1
$$
这个规则是循环的，不可能先求出结点的$A.s$或子结点的$B.i$中的一个值。

> 从计算的角度上看，给定一个SDD，很难确定是否存在属性值上的循环依赖关系，但存在SDD的一个有用子类，它能保证对每棵语法分析树都存在一个求值顺序。

当一棵语法分析树的结构和源代码的抽象语法不匹配时，继承属性是很有用的。因为文法不是为了翻译而定义的，是为了语法分析而进行定义的，因此可能产生不匹配的情况。

> [!tip]
>
> 现在再实现一个无左递归的SDD文法，用于计算`3*5`这样的项。
>
> | 编号 | 产生式             | 语义规则                                         |
> | ---- | ------------------ | ------------------------------------------------ |
> | 1    | $T\to FT'$         | $T’.inh = F.val; T.val = T’.syn$                 |
> | 2    | $T’\to*FT’_1$      | $T'_1.inh = T'.inh\times F.val; T’.syn=T'_1.syn$ |
> | 3    | $T’\to\epsilon$    | $T'.syn=T'.inh$                                  |
> | 4    | $F→\textbf{digit}$ | $F.val=\textbf{digit}.lexval$                    |
>
> 自顶向下的过程中，第一个输入`3`将与`*`不在同一棵子树下，我们需要使用继承属性将运算分量传递给运算符`*`。非终结符$T$和$F$各自有一个综合属性$val$，终结符$\textbf{digit}$有一个综合属性$lexval$，非终结符$T'$有一个继承属性$inh$和一个综合属性$syn$。
>
> 这些语义规则基于如下思想：运算符 `*` 的做运算分量是通过继承得到的。也就是说，$T'\to∗FT'$的头部继承了产生体中的`*`左运算分量。当递归地处理完毕后，这个结果就通过综合属性传递到树的根部。
>
> ![image-20261103182939611](.\pictures\image-20261103182939611.png)

### 5.1.3练习

> [!warning]
>
> 对于SDD
>
> | 编号 | 产生式                | 语义规则                      |
> | ---- | --------------------- | ----------------------------- |
> | 1    | $L\to E\textbf{n}$    | $L.val=E.val$                 |
> | 2    | $E\to E_1+T$          | $E.val=E_1.val+T.val$         |
> | 3    | $E\to T$              | $E.val=T.val$                 |
> | 4    | $T\to T_1∗F$          | $T.val=T_1.val\times F.val$   |
> | 5    | $T\to F$              | $T.val = F.val$               |
> | 6    | $F\to(E)$             | $F.val = E.val$               |
> | 7    | $F\to \textbf{digit}$ | $F.val=\textbf{digit}.lexval$ |
>
> 给出下列表达式对应的注释语法分析树：
>
> 1. `(3+4)*(5+6)n`
> 2. `1*2*3*(4+5)n`
> 3. `(9+8*(7+6)+5)*4n`

> [!warning]
>
> 扩展这一节例子中第二个SDD，使它可以像第一个SDD所示的那样处理表达式。

> [!warning]
>
> 使用你在上一练习得到的SDD，重复上上个练习。

## 5.2SDD求值顺序

**依赖图（dependency graph）**是一个有用的工具，它可以确定一棵给定的语法分析树中各个属性实例的求值顺序。注释语法分析树显示了各个属性的值，依赖图可以帮我们确定如何计算这些值。

### 5.2.1依赖图

依赖图描述了某个语法分析树中的属性实例之间的信息流。从一个属性实例到另一个属性实例的边表示计算第二个属性实例时需要第一个属性实例的值。图中的边表示语义规则所蕴含的约束。详细说明：

- 对于语法分析树的结点，比如一个标号为文法符号$X$的结点，和$X$关联的每个属性都在依赖图中有一个结点。
- 假设和产生式$p$关联的语义规则通过$X.c$的值定义了综合属性$A.b$的值 (还可能用到其他属性值)。那么相应依赖图中有一条从$X.c$到$A.b$的边。
- 假设和产生式$p$关联的一个语义规则通过$X.a$的值定义了继承属性$B.c$的值。那么在相应依赖图中有一条从$X.a$到$B.c$的边。

> [!tip]
>
> ![image-20261103193238107](.\pictures\image-20261103193238107.png)

### 5.2.2属性求值顺序

依赖图刻画了对一棵语法分析树中不同结点上的属性求值时可能采取的顺序。

如果依赖图中有一条从结点$M$到结点$N$的边，那么先对$M$对应的属性求值，再对$N$对应的属性求值即图的**拓扑排序（topological sort）**。

如果依赖图中存在任意的环，将不存在拓扑排序，即没办法对相应的SDD求值。

### 5.2.3S属性的定义

如果一个SDD的**每个属性都是综合属性**，那么这个SDD就是S-attribute Definition。S-attribute SDD可以按照分析树的结点，以任何自底向上的顺序计算各个属性值。因此S-attribute SDD可以在自底向上语法分析的过程中实现。

### 5.2.4L属性的定义

L-attribute SSD 的思想是在一个产生式体所关联的各个属性之间，依赖图的边总是从左到右。也就是说每个属性必须：

- 要么是一个综合属性；
- 要么是一个继承属性。但这个继承属性有如下规则限制。假设存在一个产生式$A\to X_1X_2\dots X_n$，且有一个通过这个产生式关联的规则计算得到的继承属性$X_i.a$，那么这个规则只能使用
  1. 和产生式的头部$A$关联的继承属性；
  2. 位于$X_i$左边的文法符号实例$X_1,X_2,⋯ ,X_{i−1}$相关的继承属性或综合属性；
  3. 和这个$X_i$实例本身相关的继承属性或综合属性，但是在由这个$X_i$的全部属性组成的依赖图中不存在环。

> 综合属性可以理解为返回值，继承属性则是参数。
>
> 右边只能用左边的参数或返回值。
>
> $A$的综合属性可以理解为最终返回值，自然可以使用其它所有属性。

因此可以确定，之前乘法文法的规则，是一个L-attribute Definition SSD。

### 5.2.5具有受控副作用的语义规则

有时一个语义规则可能出现副作用，比如打印一个结果，或将一个标识符类型加入到符号表中。

> [!tip]
>
> **查改符号表**：解析到`int x;`时，调用`symtab.put("x", INT)`，修改了全局状态。
>
> **生成目标代码**：解析到表达式加法时，调用`emit("ADD R1, R2")`或`printf`，把汇编指令打在屏幕上。

对于SDD，需要在属性文法与翻译方案之间找到一个平衡点。属性文法没有副作用，并支持任何与依赖图一致的求值顺序。翻译方案要求从左向右顺序求值，并允许语义行为包含任何代码片段。那么我们可以用以下方法之一控制SDD中的副作用：

- 支持那些不会对属性求值产生约束的附带副作用。即如果按照依赖图的任何拓扑排序进行属性求值，最终都可以产生正确的翻译结果，那么就允许副作用存在。

  > 只要不碍事。

- 对允许的求值顺序添加约束，使得以任何允许的顺序求值都会产生相同的翻译结果。这个约束可以看作隐含加入到依赖图的边。

  > 有些副作用必须讲究先来后到，既然原本的属性之间没有连线，那就连线。

简单实现一个声明 D，可以声明基本类型 T (int 或 float)，后跟一个标识符列表。假设每个标识符录入符号表条目中。假设一个标识符的类型不会影响其他标识符对应的符号表条目，条目可以按照任意顺序进行更新。另外，SDD 也不检查标识符是否被声明了多次。

> [!tip]
>
> | 编号 | 产生式                | 语义规则                                        |
> | ---- | --------------------- | ----------------------------------------------- |
> | 1    | $D\to TL$             | $L.inh=T.type$                                  |
> | 2    | $T→\textbf{int}$      | $T.type=integer$                                |
> | 3    | $T\to\textbf{float}$  | $T.type=float$                                  |
> | 4    | $L\to L1,\textbf{id}$ | $L1.inh=L.inh;addType(\textbf{id}.entry,L.inh)$ |
> | 5    | $L\to\textbf{id}$     | $addType(\textbf{id}.entry,L.inh)$              |
>
> ![image-20261103200334490](.\pictures\image-20261103200334490.png)

## 5.3语法制导翻译的应用

语法制导的翻译技术通常用于类型检查与中间代码生成。

本节主要应用于抽象语法树的构造。为了完成到中间代码的翻译，编译器接下来可能使用一组规则来编译这棵语法树（实际建立在SSD上）。

### 5.3.1抽象语法树的构建

一棵语法树中的每个结点代表一个程序构造，这个结点的子结点代表这个构造有意义的组成部分。比如表达式$E_1+E_2$的语法树结点的标号为$+$，两个子结点分别代表子表达式$E_1$和$E_2$。

> [!tip]
>
> 我们将使用具有适当数量的字段的对象来实现一棵语法分析树的各个结点。每个对象将有一个op字段，即这个结点的标号。这些对象将具有如下所述的其他字段：
>
> - 如果结点是叶结点，那么对象将有一个附加字段来存放这些叶节点的词法值。构造函数`Leaf(op, val)`创建一个叶对象。也可以把结点看作记录，那么Leaf可以返回指向叶结点对应的新记录的指针。
> - 如果结点是内部结点，那么它的附加字段的个数与该结点在语法分析树中的子结点个数相同。构造函数Node带有两个或多个参数`Node(op, c1, c2, ..., ck)`。
>
> 以下示例为S属性定义为一个简单的表达式文法构造出语法树，这个文法只有二元运算符$+$和$-$，通常这两个运算符具有相同优先级且都是左结合。所有非终结符都有一个综合属性node，表示相应抽象语法树结点。
>
> | 编号 | 产生式             | 语义规则                                                  |
> | ---- | ------------------ | --------------------------------------------------------- |
> | 1    | $E\to E_1+T$       | $E.node=\textbf{new }Node('+',E_1.node,T.node)$           |
> | 2    | $E\to E_1−T$       | $E.node=\textbf{new }Node('-',E_1.node,T.node)$           |
> | 3    | $E\to T$           | $E.node=T.node$                                           |
> | 4    | $T\to(E)$          | $T.node=E.node$                                           |
> | 5    | $T\to\textbf{id}$  | $T.node=\textbf{new }Leaf(\textbf{id},\textbf{id}.entry)$ |
> | 6    | $T\to\textbf{num}$ | $T.node=\textbf{new }Leaf(\textbf{num},\textbf{num}.val)$ |
>
> 比如说输入$a−4+c$构造一棵抽象语法树，这棵抽象语法树的结点被显示为记录，这些记录的第一个字段是op。
>
> - 抽象语法树的边用实线表示；
> - 基础的语法分析树的边用点状虚线表示（并没有真的生成它）；
> - 最后一种线状虚线表示$E.node$和$T.node$的值，每条线都指向适当的抽象语法树的结点。
>
> ![image-20261104100932893](.\pictures\image-20261104100932893.png)
>
> 在自底向上分析过程中，有如下归约序列：
> $$
> \begin{align}
> T&\to id\\
> E&\to T\\
> T&\to num\\
> E&\to E-T\\
> T&\to id\\
> E&\to E+T\\
> \end{align}
> $$
> 我们可以得到如下的抽象语法树构造步骤：
> $$
> \begin{align}
> p_1&=\textbf{new }Leaf(\textbf{id},a);\\
> p_2&=\textbf{new }Leaf(\textbf{num},4);\\
> p_3&=\textbf{new }Node('-',p_1,p_2);\\
> p_4&=\textbf{new }Leaf(\textbf{id},c);\\
> p_5&=\textbf{new }Node('+',p_3,p_4);\\
> \end{align}
> $$
> 如果改用自顶向下语法分析，得到的抽象语法树是相同的，其构造步骤也相同，但语法分析树的构造与抽象语法树的构造有极大不同。
>
> > 原文法蕴含左递归，需要先去除左递归。
>
> $$
> \begin{align}
> E&\to TE'\\
> E'&\to+TE'\\
> E'&\to-TE'\\
> E'&\to\epsilon\\
> T&\to(E)\\
> T&\to id\\ 
> T&\to num\\ 
> \end{align}
> $$
>
> | 编号 | 产生式             | 语义规则                                                     |
> | ---- | ------------------ | ------------------------------------------------------------ |
> | 1    | $E\to TE'$         | $E.node=E'.syn;E'.inh=T.node$                                |
> | 2    | $E'\to+TE_1'$      | $E'_{1}.inh=\textbf{new }Node('+',E'.inh,T.node); E'.syn=E'_{1}.syn$ |
> | 3    | $E'\to−TE_1'$      | $E'_{1}.inh=\textbf{new }Node('-',E'.inh,T.node); E'.syn=E'_{1}.syn$ |
> | 4    | $E'\to\epsilon$    | $E'.syn=E'.inh$                                              |
> | 5    | $T\to(E)$          | $T.node=E.node$                                              |
> | 6    | $T\to\textbf{id}$  | $T.node=\textbf{new }Leaf(\textbf{id},\textbf{id}.entry)$    |
> | 7    | $T\to\textbf{num}$ | $T.node=\textbf{new }Leaf(\textbf{num},\textbf{num}.val)$    |
>
> 归约序列：
> $$
> \begin{align}
> E&\to TE'\\
> T&\to\textbf{id}\\
> E'&\to-TE'\\
> T&\to\textbf{num}\\
> E'&\to+TE'\\
> T&\to\textbf{id}\\
> E'&\to\epsilon
> \end{align}
> $$
> 从上到下，从左到右为节点编号，用$p_i$表示综合属性，$p_i'$表示继承属性，有抽象语法树构造步骤：
> $$
> \begin{align}
> p_1&=p_3\\
> p_3'&=p_2\\
> p_2&=\textbf{new }Leaf(\textbf{id},a)\\
> p_5'&=\textbf{new }Node('-',p_3',p_4)\\
> p_3&=p_5\\
> p_4&=\textbf{new }Leaf(\textbf{num},4)\\
> p_7'&=\textbf{new }Node('+',p_5',p_6)\\
> p_5&=p_7\\
> p_6&=\textbf{new }Leaf(\textbf{id},c)\\
> p_7&=p_7'
> \end{align}
> $$
> 把直有$=$的步骤处理一下，就可以得到相同的抽象语法树。
>
> 对于同样的表达式`a-4+c`将有不一样的依赖图：
>
> ![image-20261104110239517](.\pictures\image-20261104110239517.png)
>
> 

### 5.3.2类型的结构

当语法分析树的结构与输入的抽象语法树结构不同时，继承属性是很有用的。这种情况下，继承属性可以用来将信息从语法分析树的一部分传递到另一部分。

> [!tip]
>
> 比如C语言中的`int[2][3]`，相应的表达式可以是`array(2, array(3, integer))`。因此我们可以尝试用以下的SDD来构造语法分析树。
>
> | 产生式                  | 语义规则                                      |
> | ----------------------- | --------------------------------------------- |
> | $T\to BC$               | $T.t=C.t;C.b=B.t$                             |
> | $B\to\textbf{int}$      | $B.t=integer$                                 |
> | $B\to\textbf{float}$    | $B.t=float$                                   |
> | $C\to[\textbf{num}]C_1$ | $C.t=array(\textbf{num}.val,C_1.t);C_1.b=C.b$ |
> | $C\to\epsilon$          | $C.t=C.b$                                     |
>
> 非终结符$B$和$T$有一个表示类型的综合属性$t$，非终结符$C$有两个属性：继承属性$b$和综合属性$t$。继承属性$b$将一个基本类型沿树向下传播，而综合属性$t$则收集最终得到的结果。
>
> ![image-20261104182752273](.\pictures\image-20261104182752273.png)

### 5.3.3练习

> [!warning]
>
> 下面是涉及运算符$+$和整数或浮点运算分量的表达式的文法。区分浮点数的方法是看它有无小数点。
> $$
> E\to E+T|T
> $$
>
> $$
> T\to\textbf{num}.\textbf{num}|\textbf{num}
> $$
>
> 1. 给出一个SDD来确定每个项$T$和表达式$E$的类型。
>
>    | 产生式                          | 语义规则                                                     |
>    | ------------------------------- | ------------------------------------------------------------ |
>    | $E\to E_1+T$                    | $E.type = \text{if } (E_1.type == \text{float} \lor T.type == \text{float}) \text{ then float else int}$ |
>    | $E\to T$                        | $E.type=T.type$                                              |
>    | $T\to\textbf{num}.\textbf{num}$ | $T.type=Type(float)$                                         |
>    | $T\to\textbf{num}$              | $T.type=Type(int)$                                           |
>
> 2. 扩展刚刚的SDD，使得它可以把表达式转换成为后缀表达式。使用一个单目运算符$\textbf{intToFloat}$把一个整数转换为相等的浮点数。
>
>    | 产生式                          | 语义规则                                                     |
>    | ------------------------------- | ------------------------------------------------------------ |
>    | $E\to E_1+T$                    | $\begin{aligned} E.type &= \text{if } (E_1.type == \text{float} \lor T.type == \text{float}) \text{ then float else int} \\ E.code &= \begin{cases} E_1.code\ T.code '+' & \text{if } E_1.type == T.type \\ E_1.code ' \textbf{intToFloat }'T.code ' +' & \text{if } E_1.type == \text{int} \land T.type == \text{float} \\ E_1.code\ T.code ' \textbf{intToFloat}' '+' & \text{if } E_1.type == \text{float} \land T.type == \text{int} \end{cases} \end{aligned}$ |
>    | $E\to T$                        | $E.type=T.type\\E.code=T.code$                               |
>    | $T\to\textbf{num}.\textbf{num}$ | $\begin{aligned} T.type &= \text{float} \\ T.code &= \textbf{num}_1.lexval \parallel '.' \parallel \textbf{num}_2.lexval \end{aligned}$ |
>    | $T\to\textbf{num}$              | $\begin{aligned} T.type &= \text{int} \\ T.code &= \textbf{num}.lexval \end{aligned}$ |



> [!warning]
>
> 给出一个SDD，将一个带有$+$和$*$的中缀表达式翻译成没有冗余括号的表达式。比如，因为两个运算符都是左结合的，并且$*$的优先级高于$+$ ，所以$((a*(b+c))*(d))$可翻译为$a*(b+c)*d$。
> $$
> \begin{align}
> E&\to E+T|T\\
> T&\to T*F|F\\
> F&\to (E)|num
> \end{align}
> $$

## 5.4语法制导的翻译方案

**语法制导的翻译方案（Syntax-Directed Translation Scheme，SDT）**是语法制导定义的一种补充，是在其产生式体中嵌入了程序片段的一个上下文无关文法，这些片段称为**语义动作**，它们可以出现在产生式体的任何地方。任何SDT都可以通过下面的方式实现：

首先构造一棵语法分析树，然后按照从左到右的深度优先顺序来执行这些动作，也就是说在一个前序遍历过程中执行。

通常SDT在语法分析的过程中实现，不会真的构造一棵语法分析树。但着重点我们放在两类SDD上：

- 基本文法可以用LR技术分析，且是S-attribute SDD。
- 基本文法可以用LL技术分析，且是L-attribute SDD。

在语法分析过程中实现的 SDT 可以按照如下的方式识别：将每个内嵌的语义动作替换为一个独有的**标记非终结符**。每个标记非终结符M只有一个产生式
$$
M\to\epsilon
$$
如果带有标记非终结符的文法可以使用某个方法进行语法分析，那么这个SDT就可以在语法分析过程中实现。

### 5.4.1后缀翻译方案

最简单的实现SDD的情况是第一种文法，即可以用LR技术分析，且是S-attribute SDD。这种情况下我们可以构造出一个 SDT，其中的每个动作都放在产生式的最后，并在归约为头部的时候执行这个动作。所有动作都在产生式最右端的SDT称为**后缀翻译方案**。

后缀SDT当归约发生时执行相应的语义动作。各个文法符号的属性值可以放到栈中的某个位置，使得执行归约的时候可以找到它们，最好的方法就是将属性和文法符号一起放入栈的记录里。

如果所有属性都是综合属性，且所有动作都位于产生式某位，那么我们可以在把产生式体归约成产生式头的时候计算各个属性的值。

### 5.4.2后缀SDT的语法分析栈实现

后缀SDT可以在LR语法分析的过程中实现，当归约发生时执行相应的语义动作。各个文法符号的属性值可以放到栈中的某个位置，使得执行归约的时候可以找到它们。

> 最好的方法是将属性和文法符号（或者表示文法符号的LR状态）一起放在栈中的记录里。

如果所有属性都是综合属性，并且所有动作都位于产生式的末端，那么我们可以在把产生式体归约成产生式头的时候计算各个属性的值。

> [!tip]
>
> 比如$A\to XYZ$归约：
>
> ![image-20261129082705512](.\pictures\image-20261129082705512.png)
>
> $A$将位于$X$所在的位置上。

> [!tip]
>
> 以手写计算器的文法为例，可以看到这种做法如何直观：
> $$
> \begin{align}
> &L\to E\textbf{n}&\{\text{print}(stack[top-1].val);\\
> &&top=top-1;\}\\
> &E\to E_1+T&\{stack[top-2].val=stack[top-2].val+stack[top].val;\\
> &&top=top-2;\}\\
> &E\to T&\\
> &T\to T_1*F&\{stack[top-2].val=stack[top-2].val\times stack[top].val;\\
> &&top=top-2\}\\
> &T\to F&\\
> &F\to (E)&\{stack[top-2].val=stack[top-1].val;\\
> &&top=top-2;\}\\
> &F\to\textbf{digit}&
> \end{align}
> $$
> 

### 5.4.3产生式内部带有语义动作的SDT

动作可以放在产生式体中的任何位置上。当一个动作左边的所有符号都被处理后，该动作立即执行。因此，如果有一个产生式
$$
B\to X\{a\}Y
$$
那么我们识别$X$或者所有从$X$推导出的终结符之后，动作$a$就会执行。即：

- 如果语法分析过程是自底向上的，那么我们在$X$的此次出现位于语法分析栈的栈顶时，立即执行动作$a$。
- 如果语法分析过程是自顶向下的，那么在试图展开$Y$的本次出现或输入中检测$Y$之前执行动作语义$a$。

可以在语法分析过程中实现的SDT包括后缀SDT和实现L属性的SDD介绍的L-attribute定义SDT。但不是所有的SDT都可以在语法分析过程中实现。

> [!tip]
>
> 作为SDT的极端例子，不能在自顶向下或自底向上的语法分析过程中实现这个SDT。因为语法分析程序必须在它还不知道出现在输入中的运算符是$*$还是$+$的时候，就执行打印这些操作。
>
> | 编号 | 产生式                                                       |
> | ---- | ------------------------------------------------------------ |
> | 1    | $L\to E\textbf{n}$                                           |
> | 2    | $E\to\{\text{print('+')};\}E_1+T$                            |
> | 3    | $E\to T$                                                     |
> | 4    | $T\to\{\text{print('-')};\}T_1*F$                            |
> | 5    | $T\to F$                                                     |
> | 6    | $F\to (E)$                                                   |
> | 7    | $F\to\textbf{digit}\{\text{print}(\textbf{digit}.\text{lexval});\}$ |

任何SDT都可以按照下列方法实现：

1. 忽略语义动作，对输入进行语法分析，并产生一棵语法分析树。
2. 检查每个内部结点$N$，假设它的产生式为$A\to\alpha$，将$\alpha$中的各个动作当作$N$的附加结点加入，使得$N$的子结点从左到右和$\alpha$中的符号及动作完全一致。
3. 对这棵语法分析树进行前序遍历，且当访问到一个以某个动作为标号的结点时立刻执行这个动作。

> [!tip]
>
> 现在构造表达式$3∗5+4$的语法分析树，可以按照构造的语法分析树得到这个前缀形式$+∗354$
>
> ![image-20261129084323086](.\pictures\image-20261129084323086.png)

## 5.4.4从SDT中消除左递归

由于左递归文法不能在自顶向下的语法分析中进行，因此有了消除左递归的算法。当文法是SDT的一部分时，还需要考虑如何处理其中的动作。

最简单的情况下，只关心一个SDT的动作的执行顺序的情况。如果每个动作只打印一个字符串，那就关心的是打印字符串的顺序。

当转换文法的时候，将动作当成终结符好处理。基于这个思路，文法转换保存了由文法生成的符号串中终结符的顺序，因此动作在任何从左到右分析过程中都按照相同的顺序执行（无论是LR还是LL）。

> [!tip]
>
> 消除左递归在LL文法中讲过。比如将$A\to A\alpha|\beta$转换为
> $$
> A\to\beta R\\
> R\to\alpha R|\varepsilon
> $$
> 将其应用到一个带有动作的产生式$E\to E_1+T\{\text{print('+');}\}|T$，消除左递归后得到
> $$
> E\to TR\\
> R\to+T\{\text{print('+')};\}R\\
> R\to\varepsilon
> $$

这种方式在计算S-attribute SDD时没有什么问题，但计算L-attribute SDD时需要非常小心。好消息是，可以实现一个通用的，解决单个递归产生式、单个非递归产生式并该左递归非终结符只有单个属性的方案。可以将此方案推广到多个递归/非递归产生式，但实现起来非常麻烦。

> [!tip]
> $$
> A\to A_1Y\{A.a=g(A_1.a,Y.y)\}\\
> A\to X\{A.a=f(X.x)\}
> $$
> 基础文法可以消除左递归改为
> $$
> A\to XR\\
> R\to YR|\epsilon
> $$
> 可以看出无论是在原文法上应用后缀SDT还是消除左递归后应用SDT，其结果都是相同的。只不过消除左递归后，还需要一个综合属性$R.s$沿树向上拷贝。
>
> ![image-20261129090549782](.\pictures\image-20261129090549782.png)
>
> 最终可以得到SDT
> $$
> \begin{align}
> &A\to X\{R.i=f(X.x);\}R\{A.a=R.s;\}\\
> &R\to Y\{R_1.i=g(R.i,Y.y);\}R_1\{R.s=R_1.s;\}\\
> &R\to\varepsilon\{R.s=R.i;\}
> \end{align}
> $$

### 5.4.5L属性定义的SDT

只要文法是LR的，就能保证S-attribute SDD转换成后缀SDT，后缀SDT可以正确的按照自底向上的方式进行语法分析和翻译。

现在我们考虑更加一般化的情况，L-attribute SDD。基础文法假设采用自顶向下的方式进行语法分析，只需要将动作附加到一棵语法分析树中，并对其进行前序遍历时完成动作。因此我们可以用以下规则将L-attribute SDD转换到SDT：

1. 把计算某个非终结符$A$的继承属性的动作插入到产生式体中紧靠在$A$的本次出现之前的位置上。
2. 将计算一个产生式头的综合属性动作放在最右端。

> [!tip]
> $$
> S\to\textbf{while}(C)S_1
> $$
>
> - 继承属性$S.next$是必须在$S$执行结束之后执行的代码的开始处标号。
> - 综合属性$S.code$是中间代码序列，实现了语句$S$并在最后跳转到$S.next$。
> - 继承属性$C.true$是必须在$C$为真时执行的代码的开始处标号。
> - 继承属性$C.false$是必须在$C$为假时执行的代码的开始处标号。
> - 综合属性$C.code$是一个中间代码序列，实现了表达式$C$，并根据$C$的值转跳到$C.true$或$C.false$。
>
> 实现的SDD类似
> $$
> \begin{align}
> S\to\textbf{while}(C)S_1\qquad&L_1=new();\\
> &L_2=new();\\
> &S_1.next=L_1;\\
> &C.false=S.next;\\
> &C.true=L_2;\\
> &S.code=\textbf{label}||L_1||C.code||\textbf{label}||L_2|||S_1.code
> \end{align}
> $$
> SDT类似
> $$
> \begin{align}
> S\to\textbf{while}(&\{L_1=new();L_2=new();C.false=S.next;C.true=L_2;\}\\
> C)&\{S_1.next=L_1;\}\\
> S_1&\{S.code=\textbf{label}||L_1||C.code||\textbf{label}||L_2||S_1.code\}
> \end{align}
> $$
> 

### 5.4.6练习

> [!warning]
>
> 我们在5.4.2节中提到可能根据语法分析栈中的LR状态来推导出这个状态表示了什么文法符号。我们如何推导出这个信息？

> [!warning]
>
> 改写下面的SDT：
> $$
> A\to A\{a\}B|AB\{b\}|0\\
> B\to B\{c\}A|BA\{d\}|1
> $$
> 使得基础文法变成非左递归的。这里，$a$、$b$、$c$和$d$是语义动作，$0$和$1$是终结符号。
> $$
> A\to 0A'\\
> A'\to\{a\}BA'|B\{b\}A'|\epsilon\\
> B\to 1B'\\
> B'\to\{c\}AB'|A\{d\}B'|\epsilon
> $$

> [!warning]
>
> 下面的SDT计算了一个由$0$和$1$组成的串的值。它把输入的符号串当作按照正二进制数来解释。
> $$
> \begin{align}
> B\to&B_10\{B.val=2\times B_1.val\}\\
> |&B_1.1\{B.val=2\times B_1.val+1\}\\
> |&1\{B.val=1\}
> \end{align}
> $$
> 改写这个SDT，使得基础文法不再是左递归的，但仍然可以计算出整个输入串的相同的$B.val$的值。
> $$
> \begin{aligned} B &\to 1 \; \{ R.i = 1; \} \; R \; \{ B.val = R.s; \} \\
> R &\to 0 \; \{ R_1.i = 2 \times R.i; \} \; R_1 \; \{ R.s = R_1.s; \} \\
> R &\to 1 \; \{ R_1.i = 2 \times R.i + 1; \} \; R_1 \; \{ R.s = R_1.s; \} \\
> R &\to \epsilon \; \{ R.s = R.i; \} \end{aligned}
> $$

> [!warning]
>
> 为下面的产生式写出一个L属性SDD。这里的每个产生式表示一个常见的$C$语言中那样的控制流结构。你可能需要生成一个三地址语句来跳转到某个标号$L$，此时你可以生成语句$\textbf{goto}\ L$。
>
> 1. $S\to\textbf{if }(C)S_1\textbf{ else }S_2$
> 2. $S\to\textbf{do }S_1\textbf{ while }(C)$
> 3. $S\to'\{'L'\}';L\to LS|\epsilon$
>
> 请注意，列表中的任何语句都可能包含一条从它的内部跳转到下一个语句的跳转指令，因此简单地为各个语句按顺序生成代码是不够的。

> [!warning]
>
> 把在上个练习中得到的各个SDD转换成一个SDT。

## 5.5实现L属性的SDD

### 5.5.1在递归下降语法分析中进行翻译

可以按照如下方法将一个语法分析器扩展成一个翻译器

1. 函数$A$的参数是非终结符$A$的继承属性
2. 函数$A$的返回值是非终结符$A$的综合属性集合。在函数内要进行语法分析并处理属性
   1. 决定用哪个产生式展开$A$。
   2. 需要读入终结符时，在输入中检查这些符号是否出现。
   3. 在局部变量中保存所有必要的属性值。
   4. 调用对应于被选定非终结符的函数，并提供正确的参数。

> [!tip]
>
> 详见编译原理实验中所做的。

### 5.5.2边扫描边生成代码

使用属性来构造代码并构造出很长的串，代价是很大的。通常在代码生成的时，执行一个SDT语义动作，逐步将各个代码片段加入到缓冲区或文件中。为了实现这个功能，下列要素必不可少：

1. 存在一个（或多个）非终结符的主属性。
2. 主属性是综合属性。
3. 对主属性求值规则保证：
   1. 主属性是将相关产生式体中的非终结符的主属性值连接起来得到的。
   2. 各个非终结符的主属性值在连接运算中出现的顺序，和这些非终结符在产生式体中出现的顺序相同。

可以用`print`将各个元素打印出来，修改为边扫描边生成的函数。

### 5.5.3L属性的SDD和LL语法分析

假设一个L属性的SDD的基础文法是LL文法，且按照L属性定义的SDT一节将其转换为一个SDT，其语义动作被嵌入到各个产生式中。可以LL语法分析中完成翻译过程，需要扩展语法分析栈来存放语义动作和属性求值所需的某些数据项。

额外保存**动作记录（action-record）**和**综合记录（synthesize-record）**，其中前者是即将执行的语义动作，而后者保存的是非终结符的综合属性。

- 非终结符$A$的继承属性放在表示这个非终结符的栈记录中，对这些属性求值的代码通常在仅靠$A$的上面。
- 非终结符$A$的综合属性单独的存放在仅靠$A$的下面。

> 可以理解为如下图从左往右，从上至下依次执行指令。

> [!tip]
>
> ![image-20261129105803909](.\pictures\image-20261129105803909.png)

### 5.5.4L属性的SDD的自底向上语法分析

使用自底向上的方法来完成任何可以用自顶向下的方式完成翻译过程。更准确地说，给定一个LL文法为基础的L属性SDD，可以修改为LR语法分析为基础的SDD：

1. 按照L属性定义的SDT方法构造的SDT为起点，在各个非终结符之前计算其继承属性，并在产生式后端动作中计算综合属性。
2. 对每个内嵌的语义动作，向这个文法中引入一个标记非终结符来替换它。每个这样的位置都有一个不同的标记，任意标记$M$都有一个产生式$M\to\epsilon$。
3. 如果标记非终结符在某个产生式$A\to\alpha\{a\}\beta$中替换了语义动作$a$，对$a$进行修改得到$a'$，且将$a'$关联到$M\to\epsilon$上。这个动作$a'$
   1. 将动作$a$需要的$A$或$\alpha$中符号的任何属性作为$M$的继承属性进行拷贝。
   2. 按照$a$中的方法计算各个属性，但计算得到的属性作为$M$的综合属性。

> [!tip]
>
> 简单地说，假设有产生式$A\to BC$，继承属性$B.i$由$A.i$计算得到。则有SDT片段$A\to\{B.i=f(A.i);\}BC$。用上述规则修改SDT，将其修改为
> $$
> A\to MBC\\
> M\to\{M.i=A.i;M.s=f(M.i);\}
> $$
> 那么对于的while示例，可以改写为
> $$
> S\to\textbf{while}(MC)NS_1\\
> M\to\epsilon\\
> N\to\epsilon
> $$


"#;

fn inspect_markdown(raw: &str) {
    let normalized = markdown2html::lexer::normalize(raw);
    println!("{}\n\n", normalized);
    for (idx, line) in normalized.split('\n').enumerate() {
        let line_no = idx + 1;
        let mut cur = markdown2html::lexer::block::LineCursor::new(line);
        let mut prefixes: Vec<markdown2html::lexer::block::BlockPrefix> = Vec::new();
        loop {
            if cur.try_consume_blockquote() {
                prefixes.push(markdown2html::lexer::block::BlockPrefix::BlockQuote);
            } else if let Some(list_item) = cur.try_consume_list_marker() {
                prefixes.push(list_item);
            } else {
                break;
            }
        }
        let leaf = cur.scan_leaf_start();
        println!("L{:03} | raw: {:?}", line_no, line);
        if !prefixes.is_empty() {
            println!("     | prefixes: {:?}", prefixes);
        }
        println!("     | leaf: {:?}", leaf);
        let inline_payload = match &leaf {
            markdown2html::lexer::block::LeafStart::AtxHeading { content, .. } => Some(*content),
            markdown2html::lexer::block::LeafStart::Text(text) => Some(*text),
            _ => None,
        };
        if let Some(payload) = inline_payload {
            if payload.contains('|') {
                println!("     | table_cells: {:?}", markdown2html::lexer::block::split_table_cells(payload));
            }
            let tokens = markdown2html::lexer::inline::InlineLexer::new(payload).tokenize();
            println!("     | inline tokens:");
            for tok in tokens {
                println!(
                    "     |   [{:>2}..{:>2}] {:?}",
                    tok.span.start, tok.span.end, tok.kind
                );
            }
        }
        println!();
    }
}

fn main() {
    
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_lexer() {
        crate::inspect_markdown(crate::DEFAULT_SAMPLE);
    }
    #[test]
    fn test_parser() {
        let _detection = markdown2html::parser::parse(crate::DEFAULT_SAMPLE);
        println!("Ok");
    }
    #[test]
    fn test_transform() {
        let mut doc = markdown2html::parser::parse(&crate::DEFAULT_SAMPLE);
        markdown2html::transform::Pipeline::default_blog().run(&mut doc);
        println!("TOC: {:#?}", doc.meta.toc);
        println!("Math count: {}", doc.meta.math_count);
    }
    #[test]
    fn test_render() {
        let html = markdown2html::compile_page(&crate::DEFAULT_SAMPLE, "Test.html");
        let _ = crate::fs::write("/mnt/d/desktop/1.html", html);
    }
}