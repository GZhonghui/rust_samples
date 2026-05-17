// Rust 所有权专题
//
// 运行方式：
//   rustc ownership.rs && ./ownership
//
// 运行测试：
//   rustc --test ownership.rs -o ownership_test && ./ownership_test
//
// 如果你习惯 C/C++：
// - Rust 没有手写 delete/free，也没有 GC。值离开作用域时会自动 drop。
// - 同一份堆内存同一时间只有一个 owner，赋值或传参常常会发生 move。
// - 想临时读取数据，优先借用 &T；想临时修改数据，使用 &mut T。
// - 编译器通过借用检查器阻止悬垂引用、重复释放和数据竞争。

fn main() {
    stack_copy_values();
    heap_values_move_by_default();
    clone_when_you_need_two_owners();
    functions_can_take_or_borrow();
    immutable_and_mutable_borrowing();
    borrow_scopes_and_non_lexical_lifetimes();
    slices_borrow_part_of_data();
    struct_fields_have_ownership_too();
    returning_ownership();
    lifetime_annotation_example();
    ownership_in_collections();
}

fn stack_copy_values() {
    println!("\n== Copy：栈上小值通常直接复制 ==");

    // i32、bool、char、f64、元组中全是 Copy 类型时，赋值会复制值。
    // 这类似 C/C++ 中普通整数赋值：a 和 b 各有一份独立数据。
    let a = 10;
    let b = a;
    println!("a = {a}, b = {b}");

    let point = (3, 4);
    let copied_point = point;
    println!("point = {:?}, copied_point = {:?}", point, copied_point);
}

fn heap_values_move_by_default() {
    println!("\n== Move：堆上拥有资源的值默认移动所有权 ==");

    // String 拥有堆内存。变量 s1 本身在栈上，里面保存指针、长度和容量；
    // 真正的字符串内容在堆上。
    let s1 = String::from("Rust");

    // 这不是浅拷贝后让两个变量都释放同一块内存。
    // Rust 会把 s1 的所有权移动给 s2，移动后 s1 失效。
    let s2 = s1;

    // println!("{s1}"); // 取消注释会编译失败：value borrowed here after move。
    println!("s2 now owns the heap string: {s2}");

    // move 的核心价值：编译期保证同一块堆内存只会被释放一次。
}

fn clone_when_you_need_two_owners() {
    println!("\n== Clone：确实需要两份堆数据时显式深拷贝 ==");

    let original = String::from("ownership");

    // clone 会复制堆上的字符串内容，因此 original 和 duplicate 都有效。
    // Rust 要求你显式写 clone，是为了让昂贵的深拷贝在代码中可见。
    let duplicate = original.clone();

    println!("original = {original}, duplicate = {duplicate}");
}

fn functions_can_take_or_borrow() {
    println!("\n== 函数参数：传所有权还是借用 ==");

    let message = String::from("hello");

    // consume_string(message) 会拿走 String 的所有权，函数结束时 message 的堆内存被释放。
    let bytes = consume_string(message);
    println!("consumed string length in bytes = {bytes}");
    // println!("{message}"); // 取消注释会编译失败：message 已经 move。

    let name = String::from("Ferris");

    // borrow_string(&name) 只借用 name，不拿走所有权。
    // 函数返回后 name 仍然可以继续使用。
    let chars = borrow_string(&name);
    println!("name = {name}, chars = {chars}");
}

fn consume_string(value: String) -> usize {
    // 参数 value 拥有字符串。函数返回时 value 离开作用域并自动 drop。
    value.len()
}

fn borrow_string(value: &str) -> usize {
    // &str 是字符串切片引用，只读借用一段 UTF-8 字符串。
    // 这里用 chars() 统计 Unicode 字符数量，而不是字节数量。
    value.chars().count()
}

fn immutable_and_mutable_borrowing() {
    println!("\n== 借用规则：多个只读引用，或一个可变引用 ==");

    let mut text = String::from("borrow");

    // 多个不可变引用可以同时存在，因为它们都只读，不会互相破坏数据。
    let r1 = &text;
    let r2 = &text;
    println!("read through r1 = {r1}, r2 = {r2}");

    // 从这里开始，r1/r2 不再被使用。Rust 的非词法生命周期会让借用在最后一次使用后结束。
    let r3 = &mut text;
    r3.push_str(" checker");
    println!("write through r3 = {r3}");

    // 同一时间不能把不可变引用和可变引用混在一起使用：
    //
    // let read = &text;
    // let write = &mut text;
    // println!("{read}, {write}");
    //
    // 这会被拒绝，因为 read 期待数据保持不变，而 write 可以修改同一份数据。
}

fn borrow_scopes_and_non_lexical_lifetimes() {
    println!("\n== 借用作用域：引用最后一次使用后就可以结束 ==");

    let mut sentence = String::from("Rust prevents dangling references");

    let first = first_word(&sentence);
    println!("first word = {first}");

    // first 在上一行之后不再使用，所以不可变借用已经结束。
    // 因此这里可以重新获得可变借用并修改 sentence。
    sentence.push_str(" at compile time");
    println!("sentence = {sentence}");

    // 如果 first 后面还要继续使用，下面的 push_str 就会编译失败。
}

fn slices_borrow_part_of_data() {
    println!("\n== Slice：借用集合的一部分 ==");

    let text = String::from("hello world");

    // first_word 返回 &str，而不是返回下标 usize。
    // 这样返回值和原字符串绑定：只要切片还在用，原字符串就不能被可变修改。
    let word = first_word(&text);
    println!("first word in '{text}' is '{word}'");

    let numbers = [10, 20, 30, 40, 50];
    let middle = middle_three(&numbers);
    println!("middle three numbers = {:?}", middle);

    // &str 和 &[T] 都不拥有数据，只是指向原数据的一段连续范围。
}

fn first_word(s: &str) -> &str {
    // as_bytes() 让我们按字节找空格。这里只找 ASCII 空格 b' '，适合演示切片。
    for (index, &byte) in s.as_bytes().iter().enumerate() {
        if byte == b' ' {
            return &s[..index];
        }
    }
    s
}

fn middle_three(values: &[i32; 5]) -> &[i32] {
    &values[1..4]
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Book {
    title: String,
    pages: u32,
}

impl Book {
    fn new(title: &str, pages: u32) -> Self {
        Self {
            title: String::from(title),
            pages,
        }
    }

    fn title(&self) -> &str {
        // 返回 &str，表示调用者只借用标题，不拿走字段所有权。
        &self.title
    }

    fn rename(&mut self, title: &str) {
        // &mut self 允许方法修改结构体内部字段。
        self.title = String::from(title);
    }

    fn into_title(self) -> String {
        // self 按值传入，整个 Book 被消费。
        // 这样可以把 title 字段移动出来，避免额外 clone。
        self.title
    }
}

fn struct_fields_have_ownership_too() {
    println!("\n== 结构体字段也有所有权 ==");

    let mut book = Book::new("The Rust Book", 560);
    println!("book = {:?}", book);

    let borrowed_title = book.title();
    println!("borrowed title = {borrowed_title}");

    book.rename("Rust Ownership Notes");
    println!("renamed book = {:?}", book);

    let title = book.into_title();
    println!("moved title out by consuming book = {title}");
    // println!("{:?}", book); // 取消注释会编译失败：book 已经被 into_title 消费。
}

fn returning_ownership() {
    println!("\n== 返回所有权：把值交还给调用者 ==");

    let text = String::from("temporary owner");
    let text = add_suffix(text, " returned");

    // add_suffix 接收并返回 String。所有权先移动进函数，再移动回调用者。
    println!("text after ownership round trip = {text}");

    // 更常见的写法是直接借用并修改，避免来回移动：
    let mut other = String::from("borrowed");
    append_suffix(&mut other, " mutation");
    println!("other = {other}");
}

fn add_suffix(mut value: String, suffix: &str) -> String {
    value.push_str(suffix);
    value
}

fn append_suffix(value: &mut String, suffix: &str) {
    value.push_str(suffix);
}

fn lifetime_annotation_example() {
    println!("\n== 生命周期标注：说明返回引用来自哪里 ==");

    let left = String::from("short");
    let right = String::from("a much longer string");

    let result = longest(left.as_str(), right.as_str());
    println!("longest = {result}");

    // 生命周期标注不会延长任何变量的实际生命。
    // 它只是告诉编译器：返回的 &str 至少不能比 left/right 中较短的生命周期活得更久。
}

fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

fn ownership_in_collections() {
    println!("\n== 集合中的所有权 ==");

    let mut books = Vec::new();
    let title = String::from("Programming Rust");

    // push 会把 title 移动进 Vec。Vec 成为这个 String 的 owner。
    books.push(title);
    // println!("{title}"); // 取消注释会编译失败：title 已经被移动进 books。

    // 遍历 &books 表示借用每个元素，不拿走 Vec 内部元素。
    for book in &books {
        println!("borrowed from Vec = {book}");
    }

    // into_iter() 按值消费 Vec，把里面的 String 一个个移动出来。
    for book in books {
        println!("moved out of Vec = {book}");
    }
    // println!("{:?}", books); // 取消注释会编译失败：books 已被 for 循环消费。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_returns_slice_before_space() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
    }

    #[test]
    fn borrowed_string_counts_unicode_chars() {
        assert_eq!(borrow_string("Rust"), 4);
        assert_eq!(borrow_string("中文"), 2);
    }

    #[test]
    fn add_suffix_moves_value_back_to_caller() {
        let value = String::from("own");

        let value = add_suffix(value, "ership");

        assert_eq!(value, "ownership");
    }

    #[test]
    fn mutable_borrow_changes_string_in_place() {
        let mut value = String::from("borrow");

        append_suffix(&mut value, "ing");

        assert_eq!(value, "borrowing");
    }

    #[test]
    fn longest_returns_the_longer_borrowed_str() {
        let left = String::from("abc");
        let right = String::from("abcdef");

        let result = longest(&left, &right);

        assert_eq!(result, "abcdef");
    }

    #[test]
    fn book_can_borrow_mutate_and_then_move_title() {
        let mut book = Book::new("Old", 100);

        assert_eq!(book.title(), "Old");

        book.rename("New");
        assert_eq!(book.title(), "New");

        let title = book.into_title();
        assert_eq!(title, "New");
    }
}
