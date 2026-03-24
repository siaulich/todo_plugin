# To-Do List Command-Line Plugin
A simple command-line plugin for managing a to-do list. This plugin allows users to add, view, and remove tasks from their to-do list directly from the command line.

## Features
- Add tasks to the to-do list
- View all tasks in the to-do list
- Remove tasks from the to-do list

## Installation
1. Clone the repository:
```bash
git clone https://github.com/siaulich/todo_plugin.git
```
2. Navigate to the project directory:
```bash
cd todo_plugin
```
3. Compile the plugin:
```bash
cargo build --release
```
4. Run the plugin:
```bash
./target/release/todo_plugin
```

5. (Optional) Add the plugin to your command-line:
```bash
source add_todo_plugin.sh
```

## Usage
- To add a task:
```bash
todo add "Task description"
```
- To view all tasks:
```bash
todo list
```
- To remove a task:
```bash
todo rm 0
```
- To mark a task as completed:
```bash
todo done 0
```

- To clear all completed tasks:
```bash
todo clean
```

- To reset the to-do list:
```bash
todo reset
```

- To sort list to display completed tasks at the end:
```bash
todo sort
```