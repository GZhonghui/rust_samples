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

// TODO：之后再看这里的代码
fn ownership_move_clone_and_copy() {
    println!("\n== 所有权、移动、克隆与 Copy ==");

    // String 在堆上分配内存，赋值会移动所有权。
    let s1 = String::from("hello");
    let s2 = s1;
    // println!("{s1}"); // 这里会编译失败：s1 的所有权已经移动给 s2。
    println!("s2 owns the string: {s2}");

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
    // 3. 引用必须始终有效，不能悬垂。
    let r1 = &name;
    let r2 = &name;
    println!("immutable refs: {r1}, {r2}");

    let r3 = &mut name;
    r3.push('!');
    println!("mutable ref: {r3}");
}

fn calculate_length(value: &String) -> usize {
    value.len()
}

fn change(value: &mut String) {
    value.push_str(" language");
}

fn string_and_str() {
    println!("\n== String 与 &str ==");

    // &str 是字符串切片，通常指向二进制中的静态字符串或 String 的一部分。
    let literal: &str = "hello";

    // String 是可增长、拥有所有权的堆分配字符串。
    let mut owned = String::from(literal);
    owned.push(' ');
    owned.push_str("Rust");
    println!("owned = {owned}");

    // Rust 字符串是 UTF-8，按字节索引可能切到字符中间，所以不支持 s[0]。
    for ch in "中文".chars() {
        println!("char = {ch}");
    }

    for byte in "A中".bytes() {
        println!("byte = {byte}");
    }

    let hello = String::from("hello world");
    let first = first_word(&hello);
    println!("first word = {first}");
}

fn first_word(s: &str) -> &str {
    // bytes() 遍历字节；enumerate() 产生 (下标, 值)。
    for (i, &item) in s.as_bytes().iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    s
}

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
