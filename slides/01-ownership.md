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

# 🏷️ Topic 1: Ownership - Rust's Foundation

---

## Ownership Fundamentals

### 🎯 What is Ownership?

Ownership is Rust's **feature** that guarantees memory safety without garbage collection.

#### The Three Rules of Ownership 📜

1. **Each value has an owner** - There's exactly one variable that "owns" each value
2. **Only one owner at a time** - When the owner goes out of scope, the value is dropped
3. **Ownership transfers** - When you assign a value to another variable, you move it

---

### 🔍 Why Ownership Matters

<div class="mermaid">
graph TB
    subgraph "Traditional Languages"
        A[Allocation] --> B[Manual Memory Management]
        B --> C[Dangling Pointers]
        B --> D[Memory Leaks]
        A --> E[Garbage Collection]
        E --> F[Performance Overhead]
    end
    
    subgraph "Rust Approach"
        G[Allocation] --> H[Ownership System]
        H --> I[Compile-time Checks]
        I --> J[Memory Safety]
        I --> K[Zero Runtime Cost]
    end
    
    style H fill:#90EE90
    style I fill:#90EE90
</div>

---
### 🚀 Benefits of Ownership

✅ **Memory Safety**: No null pointers, no dangling references
✅ **Performance**: No garbage collection overhead
✅ **Concurrency**: Ownership enables safe parallel programming
✅ **Predictable**: Deterministic resource cleanup

> **"Ownership is not just a feature; it's a whole new way of thinking about memory management."**

---

## Memory Management & Move Semantics

### 🧠 Memory Layout Visualization

<div class="mermaid">
graph LR
    subgraph "Stack (Fast, Fixed Size)"
        S1[s1: pointer to heap]
        S2[x: 5]
        S3[y: 10]
    end
    
    subgraph "Heap (Slower, Dynamic Size)"
        H1["String: 'Hello'"]
        H2[data buffer]
    end
    
    S1 --> H1
    H1 --> H2
    
    style S1 fill:#FFB6C1
    style H1 fill:#98FB98
</div>

---
### 🔄 Move Semantics

#### What Moves and What Copies?

| **Moves** | **Copies** |
|-----------|------------|
| `String` | `i32`, `i64`, `f64` |
| `Vec<T>` | `bool`, `char` |
| `Box<T>` | Tuples of Copy types |
| Custom types | Arrays of Copy types |

---

### 📊 Ownership Transfer Flow

<div class="mermaid">
sequenceDiagram
    participant A as Original Owner
    participant B as New Owner
    participant M as Memory
    
    A->>M: Allocate value
    Note over A,M: Value is created
    A->>B: Transfer ownership
    Note over A,B: A can no longer access
    B->>M: Use value
    Note over B,M: Value is dropped when B exits scope
</div>

---
### 💡 Key Insight

When a value is **moved**, the original variable becomes **invalid**. This prevents:
- Double free errors
- Use-after-free bugs
- Data races

**Understanding move semantics is fundamental to writing efficient Rust code!**

---

## Sample Code - Ownership in Action

### 🎪 Live Coding Examples

#### Example 1: Basic Ownership Transfer

```rust
fn main() {
    let s1 = String::from("Hello, Rust! 🦀");
    let s2 = s1; // ✅ Move ownership
    
    println!("s2: {}", s2); // ✅ Works
    // println!("s1: {}", s1); // ❌ Compile error!
    
    let x = 42;
    let y = x; // ✅ Copy (i32 implements Copy)
    
    println!("x: {}, y: {}", x, y); // ✅ Both work!
}
```
---
#### Example 2: Functions and Ownership

```rust
fn takes_ownership(some_string: String) {
    println!("Received: {}", some_string);
} // some_string is dropped here

fn gives_ownership() -> String {
    let some_string = String::from("Hello from function");
    some_string // Return ownership
}

fn main() {
    let s1 = String::from("Owner");
    takes_ownership(s1); // s1 is moved
    
    let s2 = gives_ownership(); // s2 gets ownership
    println!("Got back: {}", s2);
}
```
---
#### Example 3: Cloning vs Copying

```rust
fn main() {
    // Clone: Explicit deep copy
    let s1 = String::from("Clone me");
    let s2 = s1.clone();
    
    println!("s1: {}, s2: {}", s1, s2); // Both valid!
    
    // Copy: Implicit for Copy types
    let x = 100;
    let y = x;
    
    println!("x: {}, y: {}", x, y); // Both valid!
}
```
---
### 🔍 Compilation Insights

```rust
// This demonstrates why ownership prevents bugs
fn main() {
    let data = vec![1, 2, 3];
    let first = data[0]; // ✅ Copy i32 value
    let moved_data = data; // ✅ Move entire vector
    
    println!("First element: {}", first); // ✅ Works
    // println!("Vector: {:?}", data); // ❌ Would be error
}
```

**Notice how the compiler protects you from using moved values!**

---

## Exercise 1 - Basic Ownership Transfer

### 🎯 Exercise: Fix the Ownership Code

#### 📝 Problem Statement

The following code has ownership issues. **Fix them without cloning** the data:

```rust
fn main() {
    let message = String::from("Hello, workshop!");
    // TODO: Fix the ownership issues below
    let greeting = extract_greeting(message);
    println!("Original message: {}", message);
    println!("Extracted greeting: {}", greeting);
    
    let numbers = vec![10, 20, 30];
    let sum = calculate_sum(numbers);
    println!("Sum: {}", sum);
    println!("Numbers: {:?}", numbers); // This should work!
}
```
---
```rust
fn extract_greeting(text: String) -> String {
    // TODO: Extract just the first word and return it
    // Also return the original string somehow
    String::from("Hello") // Placeholder
}

fn calculate_sum(nums: Vec<i32>) -> i32 {
    // TODO: Calculate sum without consuming the vector
    0 // Placeholder
}
```
---
#### 🎯 Learning Objectives

✅ Understand how ownership transfers between variables
✅ Practice returning ownership from functions
✅ Learn to avoid unnecessary cloning
✅ Fix common ownership compilation errors

#### 💡 Hints

- Consider **returning multiple values** from functions
- Use **references** when you need to read data without taking ownership
- Remember that **vectors don't implement Copy**

---
#### 🚀 Challenge Requirements

1. Make the code **compile without errors**
2. **No `.clone()` method calls allowed**
3. All `println!` statements should work correctly
4. Functions should have proper signatures for ownership transfer

> **Take your time to think through the ownership flow before coding!**

---

## Exercise 1 Solution

### ✅ Solution: Proper Ownership Management

#### 🔧 Fixed Code

```rust
fn main() {
    let message = String::from("Hello, workshop!");
    
    // Extract greeting and get back the original
    let (greeting, original) = extract_greeting(message);
    println!("Original message: {}", original);
    println!("Extracted greeting: {}", greeting);
    
    let numbers = vec![10, 20, 30];
    let sum = calculate_sum(&numbers); // Pass by reference
    println!("Sum: {}", sum);
    println!("Numbers: {:?}", numbers); // Still have ownership!
}
```
---
```rust
fn extract_greeting(text: String) -> (String, String) {
    // Extract first word and return both greeting and original
    let first_word = text.split(',').next().unwrap_or(&text).trim().to_string();
    (first_word, text) // Return both values
}

fn calculate_sum(nums: &Vec<i32>) -> i32 {
    // Calculate sum without taking ownership
    nums.iter().sum()
}
```

---
#### 🧠 Key Concepts Explained

1. **Multiple Return Values**:
   ```rust
   fn extract_greeting(text: String) -> (String, String)
   ```
   - Returns a **tuple** containing both the greeting and the original string
   - Original ownership is **preserved** and transferred back

2. **References for Reading**:
   ```rust
   calculate_sum(&numbers)  // Pass by reference
   ```
   - `&` creates an **immutable reference**
   - Function can **read** the data without **owning** it
   - Original vector remains **available** after the call
---
3. **Iterator Methods**:
   ```rust
   nums.iter().sum()
   ```
   - `.iter()` creates an **iterator of references**
   - `.sum()` efficiently computes the total

---

#### 💡 Why This Solution Works

<div class="mermaid">
graph LR
    A[message: String] --> B[extract_greeting]
    B --> C[greeting: String]
    B --> D[original: String]
    E[numbers: Vec] --> F[calculate_sum &Vec]
    F --> E
</div>

- **No data cloning** - everything moves or is referenced
- **Memory efficient** - no unnecessary allocations
- **Type safe** - compiler guarantees correct usage

---
#### 🚀 Common Mistakes & Fixes

| ❌ Common Error | ✅ Correct Approach |
|----------------|--------------------|
| `text.clone()` | Return the original in tuple |
| `nums.clone()` | Pass by reference `&nums` |
| Moving without returning | Use references or return ownership |

---

### 🚀 Proposed Exercises

#### A: Ownership Chain

Create a function that processes a string through multiple transformations:

```rust
fn process_text(input: String) -> (String, usize, Vec<char>) {
    // Return: (uppercase version, length, vector of chars)
    // Challenge: Do this efficiently without cloning
}
```
---
#### B: Ownership Transfer with Enums

```rust
enum Data {
    Text(String),
    Number(i32),
    List(Vec<String>),
}

fn extract_value(data: Data) -> String {
    // Extract string representation without losing data where possible
}
```



> **🎓 Next Topic**: Borrowing - How to access data without taking ownership

---

## 🎓 Summary: Ownership Mastery

✅ **Understanding**: Each value has exactly one owner
✅ **Transfer**: Assignment and function calls move ownership  
✅ **Copy vs Move**: Some types can be copied, others must be moved
✅ **References**: Access data without taking ownership
✅ **Efficiency**: Use ownership transfer to avoid unnecessary cloning

**Ownership is the foundation of Rust's safety guarantees!** 🦀