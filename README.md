# rust-tdd-by-example

Kent Beck 经典著作《测试驱动开发》（*Test-Driven Development: By Example*）的 **Rust 语言实现**，也是同名中文视频课程的配套代码仓库。

## 仓库结构

本项目是一个 Cargo Workspace，包含两个库 crate：

- `money/` — **第一部分（Part I）**：多币种案例（第 1–16 章，已完成）
- `xunit/` — **第二部分（Part II）**：自建 xUnit 测试框架（待更新）

## 快速开始

需要支持 **Rust Edition 2024** 的较新版本 Rust 工具链。

```bash
# 运行全部测试
cargo test

# 单独运行某个部分的测试
cargo test -p money
cargo test -p xunit
```

## 按章节学习

仓库中**每一章对应一个独立的 Git Commit**（目前已更新至 `ch16`），你可以随时查看演进过程或切换到任意一章的代码状态：

```bash
# 查看所有章节的提交记录
git log --oneline

# 切换到某一章的代码（把 <commit-hash> 换成对应的提交哈希）
git checkout <commit-hash>

# 随时切回最新进度
git checkout main
```

## 参考资料

- *Test-Driven Development: By Example* — Kent Beck
