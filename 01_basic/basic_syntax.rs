// Rust 基础语法总览
//
// 运行方式：
//   rustc basic_syntax.rs && ./basic_syntax
//
// 如果你习惯 C/C++：
// - Rust 默认变量不可变，想修改必须写 mut。
// - Rust 没有 null，常用 Option<T> 表示“可能没有值”。
// - Rust 没有异常，常用 Result<T, E> 表示“可能失败”。
// - Rust 通过所有权、借用、生命周期在编译期管理内存，不需要手动 free/delete。

use std::collections::HashMap;
use std::fmt::Display;

// 常量必须显式标注类型，命名通常使用全大写。
const MAX_SCORE: u32 = 100;

// type 可以给复杂类型起别名。
type UserId = u64;

fn main() {
    variables_and_basic_types();
    tuples_arrays_and_slices();
    functions_and_expressions();
    control_flow();
    ownership_move_clone_and_copy();
    borrowing_and_references();
    string_and_str();
    structs_and_methods();
    enums_options_and_match();
    pattern_matching();
    collections();
    error_handling();
    generics_traits_and_lifetimes();
    closures_and_iterators();
    modules_and_visibility();
}

fn variables_and_basic_types() {
    println!("\n== 变量与基础类型 ==");

    // Rust 变量默认不可变，类似 C++ 中默认 const 的风格。
    let x = 10;
    println!("x = {x}");
    // Q：let 和 const 有什么区别？
    // A：let 是在函数运行时创建的局部绑定，可以 shadow，也可以写成 mut。
    // const 是编译期常量，必须标注类型，不能 mut，通常定义在函数外，也可以定义在函数内。
    // 可以把 const 理解成 C/C++ 里真正的常量定义，而 let 更像“默认不可变的局部变量”。

    // 需要修改时必须写 mut。
    let mut counter = 0;
    counter += 1;
    println!("counter = {counter}");

    // 可以显式标注类型，也可以让编译器自动推导。
    let a: i32 = -42; // 有符号 32 位整数。
    let b: u64 = 42; // 无符号 64 位整数。
    let c: f64 = 3.14; // 64 位浮点数。
    let ok: bool = true; // 布尔值。
    let ch: char = '中'; // Unicode 标量值，不是单字节 char。
    println!("a={a}, b={b}, c={c}, ok={ok}, ch={ch}");

    // 整数类型常见写法：i8/i16/i32/i64/i128/isize，u8/u16/u32/u64/u128/usize。
    // isize/usize 的位宽等于目标平台指针宽度，常用于索引和长度。
    let len: usize = 3;
    println!("len = {len}");

    // 数字字面量可以加分隔符提升可读性，也可以写进制前缀。
    let million = 1_000_000;
    let hex = 0xff;
    let binary = 0b1010;
    println!("million={million}, hex={hex}, binary={binary}");

    // shadowing：可以用新的 let 重新绑定同名变量，甚至改变类型。
    let value = "123";
    let value: i32 = value.parse().expect("字符串应能解析为整数"); // 字符串解析为数字
    println!("shadowed value = {value}");

    println!("MAX_SCORE = {MAX_SCORE}");
}

fn tuples_arrays_and_slices() {
    println!("\n== 元组、数组与切片 ==");

    // 元组可以保存不同类型的固定数量数据。
    let person: (&str, i32, bool) = ("Alice", 20, true);
    println!("name={}, age={}, active={}", person.0, person.1, person.2);
    // 居然是用点操作符访问
    // 元组字段没有名字，所以用 .0、.1、.2 这种编号访问；元组结构体也是类似写法。

    // 可以用模式解构元组。
    let (name, age, active) = person;
    println!("{name}: age={age}, active={active}");

    // 数组长度固定，所有元素类型必须相同。
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    // Q：这里不初始化行吗？或者初始化为全0
    // A：普通安全 Rust 里局部变量必须先初始化才能使用，不能像 C 那样留下未初始化数组。
    // 全 0 可以用 [0; 5]，含义是“把 0 复制 5 份”。
    // 类型标注写在变量后面：[元素类型; 长度]。
    let zero_i32: [i32; 4] = [0; 4];
    let zero_f64: [f64; 4] = [0.0; 4];
    println!("zero_i32={:?}, zero_f64={:?}", zero_i32, zero_f64);
    // Q：数组默认也是不可修改的吗？
    // A：是的，绑定默认不可变。要修改元素必须写 let mut numbers = ...。

    let zeros = [0; 3]; // 等价于 [0, 0, 0]。
    println!("numbers[0]={}, zeros={:?}", numbers[0], zeros);
    // Q：{:?}是什么意思？
    // A：{:?} 使用 Debug 格式打印，适合数组、Vec、Option 等复合类型。
    // {} 使用 Display 格式，更适合单个数字、字符串这类面向用户展示的类型。

    // 切片是对连续元素的一段借用，不拥有数据。
    let middle: &[i32] = &numbers[1..4]; // 包含下标 1,2,3。左闭右开区间
    println!("middle slice = {:?}", middle);

    // TODO：演示一下切片的使用方式，修改切片数据后原始数据如何变化
    let mut editable = [10, 20, 30, 40, 50];
    {
        let part: &mut [i32] = &mut editable[1..4]; // 借用 editable 的一部分：20,30,40。
        part[0] += 1;
        part[2] += 10;
        println!("mutable slice = {:?}", part);
    } // part 的可变借用到这里结束，之后才能再次直接使用 editable。
    println!("editable after slice mutation = {:?}", editable); // [10, 21, 30, 50, 50]
}

fn functions_and_expressions() {
    println!("\n== 函数与表达式 ==");

    // 函数参数必须标注类型，返回值用 -> 标注。
    let sum = add(2, 3);
    println!("2 + 3 = {sum}");

    // Rust 中很多语法块是表达式，最后一行没有分号时作为返回值。
    // 所以一个 block 是可以有返回值的
    let bigger = {
        let left = 8;
        let right = 13;
        // Q：这样写也有点奇怪，如何理解？
        // A：把 block 理解成“能计算出一个值的一小段代码”。这里 block 的值就是 if 表达式的值。
        // 这种写法常用于需要先做几步临时计算，最后把结果赋给一个变量。
        if left > right {
            left
        } else {
            right
        }
    };
    println!("bigger = {bigger}");

    // 单元类型 () 类似 C/C++ 中 void 表示“不返回有意义的值”。
    // Q：() 是 void？那么为什么要返回？print_message 没有返回任何内容啊？这 unit 有什么意义？
    // A：Rust 里所有表达式都有类型；“没有有意义返回值”的类型就是 ()。
    // print_message 省略返回类型时等价于 -> ()，函数体最后隐式产生 ()。
    // 这样 if、match、函数调用等语法在类型系统里更统一：有值就返回具体类型，没值就返回 ()。
    let unit: () = print_message("函数也可以返回 ()");
    println!("unit = {:?}", unit);
}

// Q：函数不用声明，只需要定义？可以先使用后定义？
// A：同一个模块里的函数不需要提前声明，定义顺序不影响调用；Rust 编译器会先收集这些 item。
fn add(left: i32, right: i32) -> i32 {
    // Q：为什么返回值的写法这么奇怪？不能用return吗？
    // A：可以用 return left + right;，但 Rust 惯用写法是让最后一个无分号表达式作为返回值。
    // return 常用于提前返回；正常走到函数结尾时，用表达式更简洁。
    left + right // 没有分号，表示把这个表达式作为返回值。
}

fn print_message(message: &str) {
    println!("{message}");
}

fn control_flow() {
    println!("\n== 控制流 ==");

    let n = 7;

    // if 条件必须是 bool，不会像 C/C++ 那样把整数隐式转换为布尔。
    if n < 0 {
        println!("negative");
    } else if n == 0 {
        println!("zero");
    } else {
        println!("positive");
    }

    // if 是表达式，所以可以直接赋值。
    // 注意这里，if 是表达式，不太好理解
    // Q：那 true/false 的结果类型可以不一样吗？比如一个是整数一个是浮点数？
    // A：不行。作为表达式时，if 的每个分支必须产生同一种类型。
    // 例如 if cond { 1 } else { 2 } 可以；if cond { 1 } else { 2.0 } 不可以。
    // 如果只是执行语句、不把 if 的结果赋值，分支通常都返回 ()。
    let parity = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {parity}");

    // loop 是无限循环，可以用 break 返回一个值。
    // break 可以返回值，也就是说，循环也有返回值
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 3 {
            break count * 10;
        }
    };
    println!("loop result = {result}");

    // while 循环。
    let mut i = 0;
    while i < 3 {
        println!("while i = {i}");
        i += 1;
    }

    // for 循环常用于遍历迭代器或范围。
    // Q：这里是 开区间 和 闭区间 的区别吗？
    // A：是的。0..3 是左闭右开，包含 0、1、2；0..=3 是左闭右闭，包含 0、1、2、3。
    for x in 0..3 {
        println!("range excludes end: {x}");
    }
    for x in 0..=3 {
        println!("range includes end: {x}");
    }
}

fn ownership_move_clone_and_copy() {
    println!("\n== 所有权、移动、克隆与 Copy ==");

    // String 在堆上分配内存，赋值会移动所有权。
    let s1 = String::from("hello");
    let s2 = s1;
    // println!("{s1}"); // 这里会编译失败：s1 的所有权已经移动给 s2。
    println!("s2 owns the string: {s2}");

    // Q：String 直接赋值会移动所有权，那么普通的 i32 不会？总结一下哪些数据类型会转移，哪些不会转移
    // A：默认规则都是“赋值会移动”。区别在于：实现了 Copy trait 的类型，移动会被自动复制替代。
    // 常见 Copy 类型：整数、浮点数、bool、char、不可变引用 &T，以及只包含 Copy 字段的元组/数组。
    // 常见非 Copy 类型：String、Vec<T>、HashMap<K,V>、Box<T>，以及拥有堆内存或资源的自定义类型。
    // 判断经验：如果“按位复制后两个变量各自析构”会出问题，这种类型通常不能 Copy，只能 move 或 clone。
    // Q：上面的例子，所有权转移之后，s1就消失了？还是不能用了？还是变成啥了？
    // A：s1 这个名字仍在作用域里，但它已经处于“已被移动”的状态，不能再读取或使用。
    // 它不是变成 null，也不是空字符串；Rust 直接禁止使用它，避免两个变量同时释放同一块堆内存。

    // Q：String是非Copy，那&String是什么？
    // A：&String 是“指向 String 的不可变引用”，引用本身很小，通常就是地址，所以它是 Copy。
    // 复制 &String 只是复制这个引用，不会复制 String 的堆数据，也不会取得 String 的所有权。
    // 注意：&String 很多时候可以写成 &str，更通用；后面 calculate_length 也可以改成接收 &str。
    let original = String::from("borrowed text");
    let reference: &String = &original;
    let copied_reference = reference; // 复制的是引用本身，不复制 String 内容。
    println!("reference={reference}, copied_reference={copied_reference}");

    // let owned_string: String = reference; // 编译失败：&String 不能直接赋值给 String。
    // 如果确实要从引用得到一个新的 String，必须显式复制字符串内容。
    let owned_by_clone: String = reference.clone();
    let owned_by_to_string: String = reference.to_string();
    let owned_from_str: String = String::from(reference.as_str());
    println!(
        "owned_by_clone={owned_by_clone}, owned_by_to_string={owned_by_to_string}, owned_from_str={owned_from_str}"
    );

    // clone 会深拷贝堆数据。
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3={s3}, s4={s4}");

    // 基础标量类型通常实现 Copy，赋值后原变量仍可使用。
    let a = 10;
    let b = a;
    println!("a={a}, b={b}");

    // 函数传参也会发生移动或 Copy。
    let owned = String::from("owned value");
    takes_ownership(owned);
    // println!("{owned}"); // 编译失败：owned 已移动进函数。

    let copied = 5;
    makes_copy(copied);
    println!("copied still usable = {copied}");
}

fn takes_ownership(value: String) {
    println!("take ownership: {value}");
}

fn makes_copy(value: i32) {
    println!("copy value: {value}");
}

fn borrowing_and_references() {
    println!("\n== 借用与引用 ==");

    let text = String::from("borrow me");
    let len = calculate_length(&text); // &T 表示不可变借用。
    println!("'{text}' length = {len}");

    let mut name = String::from("Rust");
    change(&mut name); // &mut T 表示可变借用。
    println!("changed name = {name}");

    // 借用规则：
    // 1. 同一时间可以有任意多个不可变引用。
    // 2. 或者只能有一个可变引用。
    // Q：为什么只能有一个可变引用？那我要是要在多个函数中修改这个值怎么办呢？
    // A：核心原因是避免“同时读写”或“同时多处写”造成数据竞争和逻辑混乱。
    // 多个函数都要修改同一个值时，通常按顺序把 &mut 传进去：一个函数改完并结束借用，再传给下一个函数。
    // Q：这些函数不能同时运行？要是想同时运行呢？
    // A：普通 &mut T 表示独占访问，所以不能让多个线程同时拿到同一个 &mut。
    // 真要并发修改，要用后面会学的同步类型，例如 Mutex<T>、RwLock<T> 或原子类型。
    // 3. 引用必须始终有效，不能悬垂。
    // Q：什么叫有效？什么叫悬垂？
    // A：有效是指引用指向的数据还活着，而且引用期间没有违反借用规则。
    // 悬垂引用就是引用指向的数据已经被释放或离开作用域；Rust 编译器会阻止这种代码。
    // Q：所以这里的 r1 的类型是？
    // A：r1 的类型是 &String，表示“对 String 的不可变引用”。
    let r1 = &name;
    let r2 = &name;
    println!("immutable refs: {r1}, {r2}");

    let r3 = &mut name;
    r3.push('!');
    println!("mutable ref: {r3}");

    // Q：上面的注释混用了「引用」和「借用」，所以这两个到底是不是一个概念？
    // A：不是完全同一个概念。引用是值本身的类型，比如 &String 或 &mut String。
    // 借用是动作/关系：创建引用时，就是在不可变借用或可变借用原来的数据。
    let readonly_len = calculate_length(&mut name);
    println!("readonly len through mutable reference = {readonly_len}");
}

// 形参和实参都需要带 & 符号，mut 是否带也需要统一
// Q：能不能向下兼容？比如C++中 int* 可以赋值给 const int*
// A：可以从 &mut T 临时“降级”成 &T 使用，因为可变引用也有读取权限。
// 但不能反过来从 &T 升级成 &mut T，因为不可变借用没有独占修改权限。
// 例如上面的 calculate_length(&mut name) 可以调用，因为函数只需要 &String。
fn calculate_length(value: &String) -> usize {
    value.len()
}

fn change(value: &mut String) {
    value.push_str(" language");
}

fn string_and_str() {
    println!("\n== String 与 &str ==");

    // &str 是字符串切片，通常指向二进制中的静态字符串或 String 的一部分。
    // 更准确地说，"hello" 是字符串字面量，存放在程序的只读数据区；literal 是指向它的 &str。
    let literal: &str = "hello"; // 常量

    // String 是可增长、拥有所有权的堆分配字符串。
    let mut owned = String::from(literal);
    owned.push(' ');
    owned.push_str("Rust"); // 可修改
    println!("owned = {owned}");

    // Rust 字符串是 UTF-8，按字节索引可能切到字符中间，所以不支持 s[0]。
    // Q：啥意思？什么叫不支持 s[0]？你想表达什么？
    // A：String/&str 不能直接写 text[0] 取“第 0 个字符”。
    // 因为 UTF-8 里一个字符可能占多个字节，比如 "中" 占 3 个字节。
    // 如果允许 s[0]，返回的是第 0 个字节还是第 0 个字符会有歧义，而且按字节切可能切坏字符。
    // let first = "中文"[0]; // 这类写法不能编译。
    // Q：字符串不能使用下标取值不是很奇怪吗？英文字符串也不行吗？Rust能判断一个字符串是不是英文吗？
    // A：英文字符串也不能用 s[0]。Rust 不为 &str/String 实现整数下标访问，规则对所有字符串一致。
    // 编译器不会把“这个字符串刚好全是 ASCII”作为类型信息；运行时可以用 s.is_ascii() 判断。
    // 如果确定要按字节处理 ASCII，可以用 s.as_bytes()[0]；如果要按字符处理，用 s.chars().next()。
    for ch in "中文".chars() {
        println!("char = {ch}");
    }

    // chars 和 bytes 的区别是？
    // A：chars() 按 Unicode 字符遍历；bytes() 按 UTF-8 原始字节遍历。
    // "A中".chars() 是 'A' 和 '中' 两个字符；bytes() 是 1 + 3 个字节。
    for byte in "A中".bytes() {
        println!("byte = {byte}");
    }

    let hello = String::from("hello world");
    let first = first_word(&hello);
    println!("first word = {first}");
}

fn first_word(s: &str) -> &str {
    // bytes() 遍历字节；enumerate() 产生 (下标, 值)。
    // Q：这是什么循环方式？
    // A：这是“迭代器 + 模式解构”的 for 循环。
    // s.as_bytes().iter() 产生 &u8；enumerate() 把每项变成 (usize, &u8)。
    // for (i, &item) 同时取出下标 i，并把 &u8 解引用成 u8 放进 item。
    for (i, &item) in s.as_bytes().iter().enumerate() {
        if item == b' ' {
            // Q：这个下标是什么意思？
            // A：i 是空格所在的字节下标。因为英文空格是单字节，用它切字符串边界是安全的。
            // Q：我是说i前面的两个点是什么意思
            // A：.. 是范围语法。s[..i] 等价于“从开头切到 i 之前”，不包含 i。
            // 也可以写完整一点：s[0..i]。类似地，s[i..] 表示从 i 到结尾，s[a..b] 表示 [a, b)。
            return &s[..i];
        }
    }
    // 这种奇葩的写法真的很难看...
    // 确实不算直观。这里是为了提前展示切片和迭代器；以后也可以用 split_whitespace() 写得更直接。
    s
}

// Q：这是什么东西解释一下，#的一行是干什么的？
// A：#[derive(...)] 是属性 attribute，类似给编译器的指令。
// derive 会让编译器自动为这个类型生成某些 trait 的实现。
// Debug 允许用 {:?} 打印 User；Clone 允许调用 user.clone() 做显式复制。
#[derive(Debug, Clone)]
struct User {
    id: UserId,
    name: String,
    active: bool,
}

// 元组结构体：字段没有名字，适合轻量包装。
#[derive(Debug)]
struct Point(i32, i32);

// 单元结构体：没有字段，可用于类型标记。
#[derive(Debug)]
struct AlwaysEqual;

impl User {
    // 关联函数，类似 C++ 静态成员函数，调用方式 User::new(...)。
    fn new(id: UserId, name: String) -> Self {
        Self {
            id,
            name,
            active: true,
        }
    }

    // 方法的第一个参数是 self、&self 或 &mut self。
    fn display_name(&self) -> &str {
        &self.name
    }

    fn deactivate(&mut self) {
        self.active = false;
    }
}

fn structs_and_methods() {
    println!("\n== 结构体与方法 ==");

    let mut user = User::new(1, String::from("Alice"));
    println!("user = {:?}", user);
    println!("display_name = {}", user.display_name());

    user.deactivate();
    println!("after deactivate = {:?}", user);

    // 结构体更新语法：复用已有结构体的剩余字段。
    let user2 = User {
        id: 2,
        name: String::from("Bob"),
        ..user.clone()
    };
    println!("user2 = {:?}", user2);

    let p = Point(3, 4);
    println!("point x={}, y={}", p.0, p.1);

    let marker = AlwaysEqual;
    println!("marker = {:?}", marker);
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

impl Message {
    fn call(&self) {
        println!("message call: {:?}", self);
    }
}

fn enums_options_and_match() {
    println!("\n== 枚举、Option 与 match ==");

    let messages = [
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("hello")),
        Message::ChangeColor(255, 0, 0),
    ];

    for message in &messages {
        message.call();
        match message {
            Message::Quit => println!("quit"),
            Message::Move { x, y } => println!("move to ({x}, {y})"),
            Message::Write(text) => println!("write: {text}"),
            Message::ChangeColor(r, g, b) => println!("rgb({r}, {g}, {b})"),
        }
    }

    // Option<T> 用于表示可能有值，也可能没有值。
    let some_number: Option<i32> = Some(5);
    let absent_number: Option<i32> = None;
    println!("some_number = {:?}", some_number);
    println!("absent_number = {:?}", absent_number);

    // if let 适合只关心一种匹配情况。
    if let Some(value) = some_number {
        println!("got value = {value}");
    }
}

fn pattern_matching() {
    println!("\n== 模式匹配 ==");

    let number = 13;
    match number {
        1 => println!("one"),
        2 | 3 | 5 | 7 | 11 => println!("small prime"),
        13..=19 => println!("teen"),
        _ => println!("other"), // _ 是兜底匹配。
    }

    let pair = (0, -2);
    match pair {
        (0, y) => println!("x is zero, y={y}"),
        (x, 0) => println!("y is zero, x={x}"),
        (x, y) => println!("x={x}, y={y}"),
    }

    let user = User::new(7, String::from("Carol"));
    let User { id, name, active } = user;
    println!("destructured user: id={id}, name={name}, active={active}");
}

fn collections() {
    println!("\n== 常用集合 ==");

    // Vec<T> 是动态数组，类似 C++ std::vector。
    let mut values = Vec::new();
    values.push(10);
    values.push(20);
    values.push(30);
    println!("values = {:?}", values);

    // get 返回 Option<&T>，比直接索引更安全。
    match values.get(1) {
        Some(value) => println!("values[1] = {value}"),
        None => println!("index out of bounds"),
    }

    for value in &values {
        println!("borrowed vec item = {value}");
    }

    for value in &mut values {
        *value += 1; // 解引用后修改元素。
    }
    println!("mutated values = {:?}", values);

    // HashMap<K, V> 类似 C++ std::unordered_map。
    let mut scores = HashMap::new();
    scores.insert(String::from("Alice"), 95);
    scores.insert(String::from("Bob"), 80);

    let name = String::from("Alice");
    let score = scores.get(&name).copied().unwrap_or(0);
    println!("{name}'s score = {score}");

    // entry 常用于“如果不存在就插入”。
    scores.entry(String::from("Carol")).or_insert(70);
    println!("scores = {:?}", scores);
}

fn error_handling() {
    println!("\n== 错误处理 ==");

    // panic! 表示不可恢复错误，会终止当前线程。基础学习阶段先知道即可。
    // panic!("something went wrong");

    // Result<T, E> 表示可能成功 Ok(T)，也可能失败 Err(E)。
    match parse_number("42") {
        Ok(value) => println!("parsed value = {value}"),
        Err(error) => println!("parse error = {error}"),
    }

    match parse_number("not a number") {
        Ok(value) => println!("parsed value = {value}"),
        Err(error) => println!("parse error = {error}"),
    }

    // unwrap 会在 Err/None 时 panic，示例代码可以用，生产代码要谨慎。
    let value = "123".parse::<i32>().unwrap();
    println!("unwrap parsed value = {value}");

    // expect 与 unwrap 类似，但可以提供错误信息。
    let value = "456".parse::<i32>().expect("这里应当是合法整数");
    println!("expect parsed value = {value}");
}

fn parse_number(text: &str) -> Result<i32, String> {
    // map_err 把标准库错误转换为本函数想暴露的错误类型。
    text.parse::<i32>()
        .map_err(|error| format!("'{text}' 不是合法整数: {error}"))
}

// 泛型函数：T 可以代表多种具体类型。
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut largest = items[0];
    for &item in items {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// trait 定义共享行为，类似接口或抽象基类。
trait Summary {
    fn summarize(&self) -> String;

    // trait 可以提供默认方法。
    fn short_summary(&self) -> String {
        String::from("(read more...)")
    }
}

struct Article {
    title: String,
    author: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

// 参数使用 impl Trait，表示任何实现了 Summary 的类型都可以传入。
fn notify(item: &impl Summary) {
    println!("notification: {}", item.summarize());
}

// where 子句适合把复杂泛型约束写得更清晰。
fn print_twice<T>(value: T)
where
    T: Display + Copy,
{
    println!("{value}, {value}");
}

// 生命周期标注描述引用之间的有效期关系，不改变实际生命周期。
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

fn generics_traits_and_lifetimes() {
    println!("\n== 泛型、trait 与生命周期 ==");

    let ints = [1, 9, 3, 7];
    let chars = ['a', 'z', 'm'];
    println!("largest int = {}", largest(&ints));
    println!("largest char = {}", largest(&chars));

    let article = Article {
        title: String::from("Rust Notes"),
        author: String::from("Alice"),
    };
    notify(&article);
    println!("short summary = {}", article.short_summary());

    print_twice(8);

    let first = String::from("short");
    let second = String::from("much longer");
    let result = longest(&first, &second);
    println!("longest = {result}");
}

fn closures_and_iterators() {
    println!("\n== 闭包与迭代器 ==");

    // 闭包可以捕获周围环境，参数和返回类型通常可由编译器推导。
    let factor = 2;
    let multiply = |x: i32| x * factor;
    println!("multiply(5) = {}", multiply(5));

    let values = vec![1, 2, 3, 4, 5];

    // iter() 产生不可变引用迭代器。
    let doubled: Vec<i32> = values.iter().map(|&x| x * 2).collect();
    println!("doubled = {:?}", doubled);

    // filter 的闭包返回 bool。
    let even: Vec<i32> = values.iter().copied().filter(|x| x % 2 == 0).collect();
    println!("even = {:?}", even);

    // fold 类似累加器。
    let sum = values.iter().fold(0, |acc, &x| acc + x);
    println!("sum = {sum}");

    // into_iter() 会消费集合并移动元素。
    for value in values.into_iter() {
        println!("owned item = {value}");
    }
}

mod classroom {
    // pub 表示对模块外可见；没有 pub 时默认私有。
    pub fn public_lesson() {
        println!("public lesson");
        private_lesson();
    }

    fn private_lesson() {
        println!("private lesson inside module");
    }

    pub mod nested {
        pub fn hello() {
            println!("hello from nested module");
        }
    }
}

fn modules_and_visibility() {
    println!("\n== 模块与可见性 ==");

    classroom::public_lesson();
    classroom::nested::hello();
    // classroom::private_lesson(); // 编译失败：私有函数不能从模块外访问。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn first_word_works() {
        assert_eq!(first_word("hello rust"), "hello");
        assert_eq!(first_word("hello"), "hello");
    }

    #[test]
    fn longest_works() {
        assert_eq!(longest("abc", "ab"), "abc");
    }
}
