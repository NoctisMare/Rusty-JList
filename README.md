# Rust TodoList JSON

A lightweight, terminal-based Todo List application built with **Rust** that stores tasks locally in JSON files.

Manage your daily tasks directly from your terminal with a simple command-line experience. No database required — your tasks are stored persistently in JSON files.

## ✨ Features

- **Terminal-Based:** Manage tasks directly from the command line.
- **JSON Storage:** Saves tasks in JSON files.
- **Persistent Data:** Tasks remain available between application runs.
- **Lightweight:** Built with Rust without requiring an external database.
- **Simple & Fast:** Minimal design focused on productivity.
- **Local Storage:** Your data stays on your machine.
- **Modular Architecture:** Organized into separate modules for input, storage, terminal operations, and todo management.

## 🛠️ Built With

- [Rust](https://www.rust-lang.org/) – Programming language.
- [Cargo](https://doc.rust-lang.org/cargo/) – Rust package manager and build system.
- JSON – Data storage format.

## 📦 Installation

### Prerequisites

Make sure you have Rust and Cargo installed on your machine.

You can install them using [rustup](https://rustup.rs/).

Check your Rust installation:

```bash
rustc --version
cargo --version
```

### Clone the Repository

```bash
git clone https://github.com/NoctisMare/Rusty-JList.git
```

Navigate into the project directory:

```bash
cd Rusty-JList
```

## 🚀 Usage

Run the application using Cargo:

```bash
cargo run
```

Alternatively, build the application first:

```bash
cargo build --release
```

Run the compiled executable:

```bash
./target/release/rust-todo-json
```

Follow the terminal instructions to manage your todo list.

> **Note:** Available commands depend on the current implementation.

## 💾 Data Storage

This application uses JSON files to store todo list data locally.

Example JSON structure:

```json
[
  {
    "id": 1,
    "title": "Learn Rust",
    "completed": false
  },
  {
    "id": 2,
    "title": "Build a CLI application",
    "completed": true
  }
]
```

Tasks are saved and loaded without requiring an external database.

## 📁 Project Structure

```text
.
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
└── src
    ├── input
    │   ├── get_line.rs
    │   └── mod.rs
    ├── main.rs
    ├── storage
    │   ├── json.rs
    │   └── mod.rs
    ├── terminal
    │   └── mod.rs
    └── todo
        ├── mod.rs
        ├── todo_error.rs
        └── todo.rs
```

## 🎯 Project Goals

This project demonstrates fundamental Rust programming concepts:

- File handling in Rust.
- JSON serialization and deserialization.
- Structs, enums, and data modeling.
- Error handling with Rust's `Result` and `Option` types.
- Modular application architecture.
- Command-line application development.
- Reading and writing persistent data.
- Managing dependencies with Cargo.

## 🔮 Future Improvements

- [ ] Add task priorities.
- [ ] Add due dates and reminders.
- [ ] Add task search and filtering.
- [ ] Improve terminal UI.
- [ ] Add task categories.
- [ ] Add unit tests.
- [ ] Improve error handling.

## 🤝 Contributing

Contributions, suggestions, and improvements are welcome!

1. Fork the repository.
2. Create a new branch.
3. Make your changes.
4. Commit your changes.
5. Open a Pull Request.

## 📄 License

This project is open-source. See the [LICENSE](LICENSE) file for more information.

---

<p align="center">
  Built with ❤️ and Rust.
</p>
