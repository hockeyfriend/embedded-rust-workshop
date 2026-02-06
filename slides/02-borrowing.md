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

# 📚 Topic 2: Borrowing - Safe Access Without Ownership

---

## Borrowing Fundamentals

### 🎯 What is Borrowing?

Borrowing allows you to **access data without taking ownership**, using references (`&` and `&mut`).

#### The Two Types of References 🔗

1. **Immutable References** (`&T`) - Read-only access
2. **Mutable References** (`&mut T`) - Read-write access

---
### 📜 The Borrowing Rules

<!-- ```mermaid -->
<div class="mermaid">
graph TD
    A[Reference Rules] --> B[Immutable References]
    A --> C[Mutable References]
    
    B --> D[✅ Multiple &T allowed]
    C --> E[✅ Only one &mut T allowed]
    
    D --> F[❌ No &mut T with &T]
    E --> F
</div>

---
#### Golden Rules of Borrowing 🏆

1. **You can have multiple immutable references** (`&T`)
2. **You can have exactly one mutable reference** (`&mut T`)
3. **You cannot have mutable and immutable references simultaneously**
---
### 🔍 Why Borrowing Matters

<!-- ```mermaid -->
<div class="mermaid">
graph LR
    subgraph sg1 ["Without Borrowing"]
        A1[Need data] --> B1[Take ownership]
        B1 --> C1[Original lost]
        C1 --> D1[Clone = Overhead]
    end
    
    subgraph sg2 ["With Borrowing"]
        A2[Need data] --> B2[Borrow reference]
        B2 --> C2[Original remains]
        C2 --> D2[Zero overhead]
    end
    sg1 ~~~ sg2
    style B2 fill:#90EE90
    style D2 fill:#90EE90
</div>

---

### 🚀 Benefits of Borrowing

✅ **Efficiency**: No need to clone or copy data

✅ **Flexibility**: Multiple parts of code can access same data

✅ **Safety**: Compile-time checks prevent data races

✅ **Performance**: Zero-cost abstractions

> **"Borrowing is Rust's answer to the age-old problem of safe shared access to data."**

---

## Lifetimes & Memory Safety

### ⏰ What Are Lifetimes?

Lifetimes are **compile-time guarantees** that references will always be valid.


### 🔍 Lifetime Visualization

<!-- ```mermaid -->
<div class="mermaid">
graph TD
    subgraph "Function Scope"
        F1[Function starts]
        F2[Parameters received]
        F3[Function body]
        F4[Function returns]
        F5[Function ends]
    end
    
    subgraph "Data Lifetime"
        D1[Data created]
        D2[Data valid]
        D3[Data dropped]
    end
    
    F2 --> D1
    F4 --> D3
    F3 --> D2
    
    style D2 fill:#98FB98
    style D1 stroke:#ff6b6b,stroke-width:2px
    style D3 stroke:#ff6b6b,stroke-width:2px
</div>

---

### 🔄 Reference Lifetime Rules

#### Lifetime Elision Rules

```rust
// Rule 1: Each input parameter gets its own lifetime
fn rule1(x: &str, y: &str) -> &str  // becomes: fn rule1<'a, 'b>(x: &'a str, y: &'b str) -> &str

// Rule 2: If only one input lifetime, assign it to all outputs
fn rule2(s: &str) -> &str  // becomes: fn rule2<'a>(s: &'a str) -> &'a str

// Rule 3: If &self or &mut self is a parameter, assign its lifetime to outputs
fn rule3(&self) -> &str     // becomes: fn rule3<'a>(&'a self) -> &'a str
```

---

### 📊 Lifetime Flowchart
<!-- ```mermaid -->
<div class="mermaid">
flowchart LR
    A[Reference Created] --> B{Type of Reference?}
    
    B -->|Immutable| C[&T]
    B -->|Mutable| D[&mut T]
    
    C --> E[Multiple borrowers allowed]
    D --> F[Exclusive access only]
    
    E --> G[All references must outlive the data]
    F --> G
    
    G --> H[Compile-time verification]
    H --> I[✅ Safe Code]
    
    style I fill:#90EE90
</div>

> **Lifetimes are the compiler's way of ensuring your references never point to invalid data!**

---

## Sample Code - Borrowing in Action
<!-- ### 🎪 Live Coding Examples -->
#### Example 1: Immutable vs Mutable References

```rust
fn main() {
    let mut s = String::from("hello");    
    // ✅ Multiple immutable references
    let r1 = &s;
    let r2 = &s;
    println!("r1: {}, r2: {}", r1, r2);
    // ✅ Single mutable reference (after immutable refs are used)
    let r3 = &mut s;
    r3.push_str(", world");
    println!("r3: {}", r3);    
    // ❌ This would cause an error:
    // let r4 = &s;     // immutable
    // let r5 = &mut s;  // mutable at same time
    // println!("{r3} {r4} {r5}"); 
}
```
---
#### Example 2: String Slices

```rust
fn main() {
    let s = String::from("Hello, Rust workshop!");
    
    let word = first_word(&s);
    println!("First word: {}", word);
    
    // String slice of a specific part
    let greeting = &s[0..5];
    println!("Greeting: {}", greeting);
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..] // Return the whole string if no space found
}
```

---

### 🔍 Borrowing Gotchas

```rust
fn main() {
    let mut s = String::from("hello");
    
    {
        let r1 = &s; // immutable reference
        println!("r1: {}", r1);
    } // r1 goes out of scope here
    
    let r2 = &mut s; // now we can create mutable reference
    r2.push_str(" world");
    println!("r2: {}", r2);
}
```

**The compiler prevents you from creating dangling references at compile time!**

---

## Exercise 1 - Basic Borrowing Patterns

### 🎯 Exercise: Fix the Borrowing Code

The following code has borrowing issues. **Fix them by properly managing references**:

```rust
fn main() {
    let mut data = String::from("Rust Workshop");
    // TODO: Fix borrowing issues
    let word = extract_first_word(&data);
    let modified = append_exclamation(&mut data);
    println!("First word: {}", word);
    println!("Modified: {}", modified);
    println!("Original: {}", data); // This should work!
    // TODO: Fix the reference issue
            let numbers = vec![10, 20, 30, 40];
            let sum = sum_first_half(&numbers);
            let max = find_max(&numbers);
            println!("Sum: {}, Max: {}", sum, max);
}
```
---
```rust
fn extract_first_word(text: &String) -> &str {
    // TODO: Extract first word without taking ownership
    // Handle edge cases
    "" // Placeholder
}

fn append_exclamation(text: &mut String) -> String {
    // TODO: Append "!" and return the modified string
    // Don't take ownership
    String::new() // Placeholder
}

fn sum_first_half(nums: &Vec<i32>) -> i32 {
    // TODO: Sum first half of the vector
    0 // Placeholder
}

fn find_max(nums: &Vec<i32>) -> i32 {
    // TODO: Find maximum value
    0 // Placeholder
}
```

---

#### 💡 Hints

- Use **string slicing** (`&s[0..i]`) for first word
- Remember that **mutable references** can modify the original data
- For vectors, use **iterator methods** that work with references
- Consider using **methods like `split_whitespace()`**

#### 🚀 Requirements

1. Make the code **compile without borrowing errors**
2. All `println!` statements should display correct results
3. Functions should use **references appropriately**
4. No **unnecessary cloning** or copying

> **Think about the borrowing rules while fixing the code!**

---

## Exercise 1 Solution

### ✅ Solution: Proper Reference Management

#### 🔧 Fixed Code

```rust
fn main() {
    let mut data = String::from("Rust Workshop");
    
    let word = extract_first_word(&data);
    println!("First word: {}", word);
    
    let modified = append_exclamation(&mut data);
    println!("Modified: {}", modified);
    println!("Original: {}", data); // Still works because we used references!
    
    let numbers = vec![10, 20, 30, 40];
    let sum = sum_first_half(&numbers);
    let max = find_max(&numbers);
    println!("Sum: {}, Max: {}", sum, max);
}
```
---
```rust
fn extract_first_word(text: &String) -> &str {
    // Find first space and return slice up to that point
    match text.find(' ') {
        Some(index) => &text[0..index],
        None => text,
    }
}

fn append_exclamation(text: &mut String) -> String {
    // Modify the string in-place and return a reference
    text.push('!');
    text.clone() // Return copy for display, original is modified
}

fn sum_first_half(nums: &Vec<i32>) -> i32 {
    // Sum first half of the vector
    let half = nums.len() / 2;
    nums[..half].iter().sum()
}

fn find_max(nums: &Vec<i32>) -> i32 {
    // Find maximum using references
    *nums.iter().max().unwrap_or(&0)
}
```

---

#### 🧠 Key Concepts Explained

1. **String Slicing**:
   ```rust
   &text[0..index]  // Creates a slice reference
   ```
   - Returns a **string slice** (`&str`) without moving ownership
   - **Lifetime** is tied to the original string

2. **Mutable Reference Usage**:
   ```rust
   text.push('!')  // Modifies in-place
   ```
   - Changes the **original data** through a mutable reference
   - Original variable remains **valid** after modification

---

3. **Vector Slicing**:
   ```rust
   nums[..half].iter().sum()
   ```
   - Creates a **slice** of the first half
   - Uses **iterators** for efficient processing

4. **Iterator with max()**:
   ```rust
   *nums.iter().max().unwrap_or(&0)
   ```
   - `iter()` creates **references** to elements
   - `max()` returns **Option<&i32>`, dereferenced with `*`

---

#### 🚀 Common Borrowing Patterns

| Pattern | Usage | Benefit |
|---------|-------|---------|
| `&s` | Immutable access | Multiple readers |
| `&mut s` | Mutable access | Single writer |
| `&s[0..n]` | Slicing | Partial access |
| `s.iter()` | Iteration | Efficient processing |

---

### 🚀 Proposed Exercises

#### A: Borrowing with Enums

```rust
enum DataRef<'a> {
    String(&'a str),
    Number(&'a i32),
    List(&'a [i32]),
}

fn describe_data(data: DataRef) -> String {
    // Return description based on the data reference
}
```
---
#### B: Nested Lifetimes

```rust
struct Context<'a> {
    parent: Option<&'a Context<'a>>,
    name: &'a str,
}

impl<'a> Context<'a> {
    fn new(name: &'a str) -> Self { /* */ }
    fn add_child(&mut self, child_name: &'a str) -> Context<'a> { /* */ }
    fn get_root(&self) -> &Context<'a> { /* */ }
}
```

> **🎓 Next Topic**: Pattern Matching - Expressive Control Flow

---

## 🎓 Summary: Borrowing Mastery

✅ **References**: Access data without ownership using `&` and `&mut`
✅ **Rules**: Multiple immutable OR one mutable reference
✅ **Lifetimes**: Compile-time guarantees for reference validity
✅ **Efficiency**: Zero-cost access to shared data
✅ **Safety**: No dangling references or data races

**Borrowing makes shared access both safe and efficient!** 🦀