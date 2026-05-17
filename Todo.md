# Rust Learning Topics TODO / Rust 学习专题待办

> 本文件由 codex 生成

This repository is organized as numbered Rust learning topics. / 本仓库按编号组织 Rust 学习专题。
The first topic is basic syntax. / 第一个专题是基础语法。
The following list summarizes suggested advanced topics to add next. / 下面总结了后续建议学习和补充的高级专题。

## Recommended Learning Route / 推荐学习路线

- [x] `01_basic`: Basic syntax / 基础语法
- [x] `02_ownership`: Ownership, borrowing, and lifetimes / 所有权、借用和生命周期
- [ ] `03_struct_enum_pattern`: Structs, enums, and pattern matching / 结构体、枚举和模式匹配
- [ ] `04_error_handling`: `Option`, `Result`, and error propagation / `Option`、`Result` 和错误传播
- [ ] `05_collections_iterators`: Collections, iterators, and closures / 集合、迭代器和闭包
- [ ] `06_cargo_modules_packages`: Cargo, modules, packages, dependencies, and workspaces / Cargo、模块、包、依赖和工作区
- [ ] `07_traits_generics`: Traits, generics, and trait bounds / trait、泛型和 trait 约束
- [ ] `08_smart_pointers`: Smart pointers and interior mutability / 智能指针和内部可变性
- [ ] `09_concurrency`: Threads, channels, locks, `Send`, and `Sync` / 线程、通道、锁、`Send` 和 `Sync`
- [ ] `10_async`: `async`/`await`, futures, and async runtimes / `async`/`await`、future 和异步运行时
- [ ] `11_macros`: Declarative and procedural macros / 声明式宏和过程宏
- [ ] `12_unsafe_ffi`: Unsafe Rust, raw pointers, and FFI / Unsafe Rust、裸指针和 FFI

## Advanced Topic Details / 高级专题细节

### Ownership System / 所有权系统

- [x] Move semantics vs `Copy` / 移动语义与 `Copy`
- [x] Immutable borrowing with `&T` / 使用 `&T` 进行不可变借用
- [x] Mutable borrowing with `&mut T` / 使用 `&mut T` 进行可变借用
- [x] Borrow checker rules / 借用检查器规则
- [x] Slices: `&str` and `&[T]` / 切片：`&str` 和 `&[T]`
- [x] Lifetime basics / 生命周期基础
- [x] Lifetime annotations / 生命周期标注
- [x] Non-lexical lifetimes / 非词法生命周期

### Type System / 类型系统

- [ ] Structs and methods / 结构体和方法
- [ ] Enums and algebraic data types / 枚举和代数数据类型
- [ ] Pattern matching with `match`, `if let`, and `let else` / 使用 `match`、`if let` 和 `let else` 进行模式匹配
- [ ] Generics / 泛型
- [ ] Traits / trait
- [ ] Trait bounds / trait 约束
- [ ] Associated types / 关联类型
- [ ] `impl Trait` / `impl Trait`
- [ ] Trait objects with `dyn Trait` / 使用 `dyn Trait` 的 trait 对象
- [ ] Orphan rule and coherence / 孤儿规则和一致性规则

### Error Handling / 错误处理

- [ ] `Option<T>` for nullable values / 用 `Option<T>` 表示可空值
- [ ] `Result<T, E>` for recoverable errors / 用 `Result<T, E>` 表示可恢复错误
- [ ] The `?` operator / `?` 运算符
- [ ] Custom error types / 自定义错误类型
- [ ] `panic!` and unrecoverable errors / `panic!` 和不可恢复错误
- [ ] `thiserror` and `anyhow` / `thiserror` 和 `anyhow`

### Collections, Iterators, and Closures / 集合、迭代器和闭包

- [ ] `String` and `&str` / `String` 和 `&str`
- [ ] `Vec<T>` / `Vec<T>` 动态数组
- [ ] `HashMap<K, V>` / `HashMap<K, V>` 哈希表
- [ ] Iterator adapters / 迭代器适配器
- [ ] Lazy iterator evaluation / 迭代器的惰性求值
- [ ] Closures / 闭包
- [ ] Ownership in iterator chains / 迭代器链中的所有权

### Cargo, Modules, and Project Management / Cargo、模块和项目管理

- [ ] Cargo project layout / Cargo 项目目录结构
- [ ] `Cargo.toml` package metadata / `Cargo.toml` 包元数据
- [ ] Binary crates and library crates / 二进制 crate 和库 crate
- [ ] `src/main.rs`, `src/lib.rs`, and multiple binaries / `src/main.rs`、`src/lib.rs` 和多个二进制目标
- [ ] `mod`, `crate`, `self`, `super`, and module paths / `mod`、`crate`、`self`、`super` 和模块路径
- [ ] `use` imports and re-exports / `use` 导入和重新导出
- [ ] Public and private visibility / 公有和私有可见性
- [ ] External crates from crates.io / 从 crates.io 导入外部 crate
- [ ] Dependency version requirements / 依赖版本约束
- [ ] `Cargo.lock` and reproducible builds / `Cargo.lock` 和可复现构建
- [ ] Dev dependencies and build dependencies / 开发依赖和构建依赖
- [ ] Git dependencies and local path dependencies / Git 依赖和本地路径依赖
- [ ] Build commands: `cargo check`, `cargo build`, `cargo run`, and `cargo test` / 构建命令：`cargo check`、`cargo build`、`cargo run` 和 `cargo test`
- [ ] Debug and release profiles / debug 和 release 构建配置
- [ ] Build scripts with `build.rs` / 使用 `build.rs` 编写构建脚本
- [ ] Examples, integration tests, and benches directories / `examples`、集成测试和基准测试目录
- [ ] Cargo workspaces / Cargo 工作区
- [ ] Feature flags / feature flags 特性开关
- [ ] Documentation comments and `cargo doc` / 文档注释和 `cargo doc`

### Smart Pointers / 智能指针

- [ ] `Box<T>` / `Box<T>` 堆分配智能指针
- [ ] `Rc<T>` / `Rc<T>` 单线程引用计数
- [ ] `Arc<T>` / `Arc<T>` 线程安全引用计数
- [ ] `Cell<T>` / `Cell<T>`
- [ ] `RefCell<T>` / `RefCell<T>`
- [ ] Interior mutability / 内部可变性
- [ ] Reference cycles and `Weak<T>` / 引用循环和 `Weak<T>`

### Concurrency / 并发

- [ ] Threads / 线程
- [ ] Message passing with channels / 使用通道进行消息传递
- [ ] Shared state with `Mutex<T>` / 使用 `Mutex<T>` 共享状态
- [ ] `RwLock<T>` / `RwLock<T>` 读写锁
- [ ] `Arc<T>` in concurrent code / 并发代码中的 `Arc<T>`
- [ ] `Send` and `Sync` / `Send` 和 `Sync`

### Async Rust / 异步 Rust

- [ ] `async fn` / `async fn` 异步函数
- [ ] `.await` / `.await` 等待异步结果
- [ ] `Future` / `Future`
- [ ] Async runtimes such as Tokio / Tokio 等异步运行时
- [ ] Async IO / 异步 IO
- [ ] Tasks and cancellation / 任务和取消

### Macros / 宏

- [ ] Declarative macros with `macro_rules!` / 使用 `macro_rules!` 编写声明式宏
- [ ] Derive macros / derive 宏
- [ ] Attribute macros / 属性宏
- [ ] Function-like procedural macros / 类函数过程宏

### Unsafe Rust and FFI / Unsafe Rust 和 FFI

- [ ] Raw pointers / 裸指针
- [ ] Unsafe functions / unsafe 函数
- [ ] Unsafe blocks / unsafe 代码块
- [ ] Memory layout / 内存布局
- [ ] `repr(C)` / `repr(C)` C 兼容布局
- [ ] Calling C from Rust / 从 Rust 调用 C
- [ ] Exposing Rust functions to C / 将 Rust 函数暴露给 C

### Engineering Practices / 工程实践

- [ ] Unit tests / 单元测试
- [ ] Integration tests / 集成测试
- [ ] Documentation tests / 文档测试
- [ ] `rustfmt` / `rustfmt` 代码格式化
- [ ] `clippy` / `clippy` 静态检查
- [ ] Benchmarking / 基准测试
- [ ] Release profiles / 发布配置
