---
marp: true
theme: plato
size: 16:9
paginate: true/
##headingDivider: 2
class: 
  - lead 
##  - invert
backgroundImage: url('../bg-thi.jpg')
transition: slide
---
<style>   
   li:hover {
      background-color: rgba(5, 113, 255, 0.829);
   }
  .sizeBIG {
    font-size: 35pt;
  }
</style>
<script type="module">
  import mermaid from 'https://cdn.jsdelivr.net/npm/mermaid@10/dist/mermaid.esm.min.mjs';
  mermaid.initialize({ startOnLoad: true });
</script>


# 🦀 Rust Fundamentals Workshop
## Prof. Dr. Gian Ricardo Berkenbrock
## Prof. Dr. Ulrich Margull

---

## Welcome to Rust! 🚀

### What Makes Rust Special?

🔥 **Performance**: Zero-cost abstractions, memory safety without garbage collection

🛡️ **Reliability**: Ownership system prevents entire classes of bugs

🎯 **Productivity**: Excellent tooling, great error messages, modern language features

### Why Learn Rust in 2025?

- **Growing ecosystem**: 3x growth in production usage since 2020
- **Industry adoption**: Microsoft, Google, Amazon, Discord, and more
- **Versatile applications**: Systems programming, web assembly, embedded devices

---

### Workshop Overview

<div class="mermaid">
graph LR
    A[Ownership] --> B[Borrowing]
    B --> C[Pattern Matching]
    C --> D[Enums]
    D --> E[Error Handling]
    E --> F[Structs]
    F --> G[Traits]
    G --> H[Cargo Basics]
</div>

<br>

> **"Rust is a language that empowers everyone to build reliable and efficient software."** - Rust Team

---

## Workshop Structure & Goals

### 🎯 Learning Objectives

By the end of this workshop, you will:

✅ Understand Rust's **ownership system** and memory safety guarantees
✅ Master **borrowing and references** for safe data access
✅ Utilize **pattern matching** for expressive control flow
✅ Create **custom data types** with structs and enums
✅ Handle **errors gracefully** with Result and Option
✅ Implement **shared behavior** using traits
✅ Navigate the **Cargo ecosystem** effectively

---

### 📊 Workshop Timeline

<div class="mermaid">
gantt
    title Workshop Schedule
    dateFormat X
    axisFormat %Mm
    section Introduction
    Setup & Overview      :0, 15
    section Core Topics
    Ownership             :35
    Borrowing             :45
    Pattern Matching      :55
    Break                 :75
    Enums                 :85
    Error Handling        :95
    Structs               :105
    section Advanced Topics
    Traits                :125
    Cargo Basics          :145

</div>

---

### 🛠️ Development Environment Setup

- **VSCode** with rust-analyzer extension
- **Rust toolchain** (1.70+)
- **Pre-configured workspace** with exercises and demos

---

## How This Workshop Works

### 🏗️ Learning Approach

**Theory → Code → Practice → Solutions**

1. **📚 Theory**: Clear explanations of core concepts
2. **💻 Sample Code**: Real-world examples
3. **🎯 Exercises**: Hands-on practice
4. **✅ Solutions**: Detailed explanations

---

### 📁 Workshop Structure

```
rust-workshop/
├── exercises/     # 8 interactive exercises
├── demos/         # Live coding demonstrations  
└── slides/        # This presentation
```

---

### 🚀 Getting Started

0. **Before** Let's create a new project from scratch
1. **Open** the workshop in VSCode
2. **Navigate** to `exercises/01-ownership`
3. **Read** the exercise README
4. **Complete** the TODO sections
5. **Test** with `cargo build`
6. **Run** with `cargo run`

---

### 💡 Tips for Success

- **Read error messages carefully** - Rust provides excellent diagnostics
- **Experiment fearlessly** - The compiler is your guide
- **Ask questions** - There are no silly questions
- **Practice incrementally** - Build on each concept

**Let's dive into the fundamentals of Rust!** 🦀

---

> **🎓 Next**: Understanding Rust's revolutionary ownership system