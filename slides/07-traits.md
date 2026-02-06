# 🌟 Traits - Shared Behavior & Polymorphism

---

## Trait Fundamentals

### 🎯 What are Traits?

Traits are **Rust's way of defining shared behavior** across different types. They enable polymorphism without inheritance.

#### Basic Trait Syntax 🏗️

```rust
trait Summary {
    fn summarize(&self) -> String;
    
    fn default_summary(&self) -> String {
        format!("(Read more...)")
    }
}
```

### 📜 Trait Types & Concepts

```mermaid
graph TD
    A[Traits] --> B[Method Definitions]
    A --> C[Associated Types]
    A --> D[Generic Parameters]
    A --> E[Supertraits]
    
    B --> F[Shared behavior]
    C --> G[Type relationships]
    D --> H[Flexible implementations]
    E --> I[Inheritance hierarchy]
    
    style F fill:#98FB98
```

### 🚀 Why Traits Revolutionize Polymorphism

| **Traditional OOP** | **Rust Trait Approach** |
|-------------------|-------------------|
| ❌ Inheritance hierarchies | ✅ Composition over inheritance |
| ❌ Tight coupling | ✅ Loose coupling |
| ❌ Single inheritance | ✅ Multiple trait implementations |
| ❌ Runtime polymorphism | ✅ Compile-time polymorphism |

### 💡 Real-World Trait Examples

#### Comparable Behavior
```rust
trait PartialEq {
    fn eq(&self, other: &Self) -> bool;
    fn ne(&self, other: &Self) -> bool { !self.eq(other) }
}
```

#### Formattable Output
```rust
trait Display {
    fn fmt(&self, f: &mut Formatter) -> Result<(), Error>;
}
```

#### Iterable Collections
```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

### 🎯 Key Benefits

✅ **Shared Interface**: Common behavior across types

✅ **Zero-Cost Abstraction**: No runtime overhead

✅ **Type Safety**: Compile-time guarantee

✅ **Multiple Implementation**: A type can implement many traits

✅ **Generic Programming**: Write code for any type with trait

> **"Traits are Rust's answer to the expression problem: how to write code that works with multiple types."**

---

## Advanced Trait Features

### 🔑 Trait Implementation Patterns

#### Basic Implementation
```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    headline: String,
    content: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}, by {}", self.headline, self.content)
    }
}
```

### 🧠 Generic Traits & Bounds

```rust
// Generic trait with associated type
trait Iterator {
    type Item;  // Associated type
    
    fn next(&mut self) -> Option<Self::Item>;
    
    fn map<B, F>(self, f: F) -> Map<Self, B, F>
    where
        F: FnMut(Self::Item) -> B,
    { /* implementation */ }
}

// Trait bounds in functions
fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summarize());
}
```

### 📊 Trait Objects & Dynamic Dispatch

```rust
// Trait object - runtime polymorphism
fn draw_all(shapes: Vec<Box<dyn Draw>>) {
    for shape in shapes {
        shape.draw();
    }
}

// Static vs Dynamic dispatch
fn process_static<T: Display>(item: T) {
    // Compile-time: no overhead
}

fn process_dynamic(item: Box<dyn Display>) {
    // Runtime: virtual call overhead
}
```

### 🔄 Trait Hierarchy

```mermaid
graph TD
    A[trait Draw] --> B[trait Shape]
    A --> C[trait Text]
    
    B --> D[struct Circle]
    B --> E[struct Rectangle]
    
    C --> F[struct Label]
    C --> G[struct Button]
    
    H[All implement Draw] --> I[Can be in Vec<Box<dyn Draw>>]
    
    style H fill:#90EE90
```

### 📈 Advanced Trait Features

#### Default Implementations
```rust
trait Default {
    fn default() -> Self;
}

#[derive(Default)]
struct Point {
    x: f64,
    y: f64,
}

// Manual implementation
impl Default for Point {
    fn default() -> Self {
        Point { x: 0.0, y: 0.0 }
    }
}
```

#### Operator Overloading
```rust
#[derive(Debug, PartialEq, PartialOrd)]
struct Measurement {
    value: f64,
}

impl std::ops::Add for Measurement {
    type Output = Self;
    
    fn add(self, other: Self) -> Self {
        Measurement {
            value: self.value + other.value,
        }
    }
}
```

#### Conditional Implementation
```rust
// Only implement for types that meet certain criteria
impl<T: Display> ToString for T {
    fn to_string(&self) -> String {
        format!("{}", self)
    }
}
```

### 💡 Trait Implementation Rules

- **Coherence**: Orphan rule - at least one type/trait must be local
- **Overlap**: Conflicting implementations not allowed
- **Object Safety**: Only safe traits can become trait objects
- **Specialization**: Can override generic implementations

> **Traits provide Rust's powerful approach to polymorphism without compromising performance!**

---

## Sample Code - Traits in Action

### 🎪 Live Coding Examples

#### Example 1: Basic Trait Implementation

```rust
use std::fmt;

trait Summary {
    fn summarize(&self) -> String;
    
    fn summarize_verbose(&self) -> String {
        format!("SUMMARY: {}", self.summarize())
    }
}

#[derive(Debug)]
struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", 
                self.headline, self.author, self.location)
    }
}

#[derive(Debug)]
struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

fn notify(item: &dyn Summary) {
    println!("Breaking news! {}", item.summarize());
    println!("{}", item.summarize_verbose());
}

fn main() {
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from("The Pittsburgh Penguins once again are the best hockey team in the NHL."),
    };
    
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };
    
    notify(&article);
    notify(&tweet);
}
```

#### Example 2: Trait Bounds & Generics

```rust
use std::fmt::{Display, Debug};

trait Printable {
    fn print(&self) -> String;
}

// Implement for any type that implements Display
impl<T: Display> Printable for T {
    fn print(&self) -> String {
        format!("{}", self)
    }
}

// Generic function with trait bounds
fn print_and_debug<T>(item: T) 
where 
    T: Printable + Debug + Clone
{
    println!("Display: {}", item.print());
    println!("Debug: {:?}", item);
    let cloned = item.clone();
    println!("Cloned: {}", cloned.print());
}

#[derive(Debug, Clone)]
struct User {
    name: String,
    age: u32,
}

impl Display for User {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} (age {})", self.name, self.age)
    }
}

fn main() {
    let user = User {
        name: String::from("Alice"),
        age: 30,
    };
    
    let number = 42;
    
    print_and_debug(user);
    print_and_debug(number);
}
```

#### Example 3: Operator Overloading

```rust
use std::ops;

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
    
    fn distance(&self, other: &Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

impl Add for Point {
    type Output = Point;
    
    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Mul<f64> for Point {
    type Output = Point;
    
    fn mul(self, scalar: f64) -> Point {
        Point {
            x: self.x * scalar,
            y: self.y * scalar,
        }
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let p1 = Point::new(1.0, 2.0);
    let p2 = Point::new(3.0, 4.0);
    
    let p3 = p1 + p2;
    let p4 = p3 * 2.0;
    
    println!("p1: {}", p1);
    println!("p2: {}", p2);
    println!("p1 + p2 = {}", p3);
    println!("(p1 + p2) * 2 = {}", p4);
    println!("Distance: {:.2}", p1.distance(&p2));
}
```

#### Example 4: Trait Objects

```rust
use std::fmt;

trait Draw {
    fn draw(&self);
}

#[derive(Debug)]
struct Circle {
    radius: f64,
}

impl Draw for Circle {
    fn draw(&self) {
        println!("Drawing circle with radius {}", self.radius);
    }
}

#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Draw for Rectangle {
    fn draw(&self) {
        println!("Drawing rectangle {}x{}", self.width, self.height);
    }
}

#[derive(Debug)]
struct Button {
    label: String,
    size: f64,
}

impl Draw for Button {
    fn draw(&self) {
        println!("Drawing button '{}' (size: {})", self.label, self.size);
    }
}

fn draw_ui_component(component: Box<dyn Draw>) {
    println!("Drawing UI component: {:?}", component);
    component.draw();
}

fn main() {
    let shapes: Vec<Box<dyn Draw>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Rectangle { width: 10.0, height: 20.0 }),
        Box::new(Button { 
            label: String::from("Click me"), 
            size: 50.0 
        }),
    ];
    
    for shape in shapes {
        draw_ui_component(shape.as_ref());
    }
}
```

#### Example 5: Complex Trait with Associated Types

```rust
trait Iterator {
    type Item;
    
    fn next(&mut self) -> Option<Self::Item>;
    
    fn collect<B>(self) -> B
    where
        B: FromIterator<Self::Item>,
    {
        B::from_iter(self)
    }
}

struct Counter {
    current: u32,
    max: u32,
}

impl Iterator for Counter {
    type Item = u32;
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.max {
            let result = Some(self.current);
            self.current += 1;
            result
        } else {
            None
        }
    }
}

fn main() {
    let mut counter = Counter { current: 0, max: 5 };
    
    println!("Counter values:");
    while let Some(value) = counter.next() {
        println!("  {}", value);
    }
    
    let numbers: Vec<u32> = Counter { current: 0, max: 10 }
        .take(5)
        .collect();
    
    println!("Collected: {:?}", numbers);
}
```

### 🔍 Advanced Trait Patterns

```rust
// Trait with lifetime parameters
trait AsRef<T: ?Sized> {
    fn as_ref(&self) -> &T;
}

impl<T> AsRef<T> for T {
    fn as_ref(&self) -> &T {
        self
    }
}

impl AsRef<str> for String {
    fn as_ref(&self) -> &str {
        &self
    }
}
```

**Traits enable powerful abstractions while maintaining zero-cost performance!**

---

## Exercise 1 - Basic Trait Implementation

### 🎯 Exercise: Create Shape Drawing System

#### 📝 Problem Statement

Implement a **drawing system** using traits for different shapes:

```rust
use std::fmt;

// TODO: Define the Draw trait
trait Draw {
    // Define method signature:
    // fn draw(&self) that prints shape information
    fn area(&self) -> f64 {
        // Default implementation returns 0.0
        0.0
    }
    
    fn perimeter(&self) -> f64 {
        // Default implementation returns 0.0
        0.0
    }
}

#[derive(Debug)]
struct Circle {
    x: f64,
    y: f64,
    radius: f64,
}

#[derive(Debug)]
struct Rectangle {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Debug)]
struct Triangle {
    x: f64,
    y: f64,
    base: f64,
    height: f64,
}

// TODO: Implement Draw for Circle
impl Draw for Circle {
    fn draw(&self) {
        // TODO: Draw circle with position and radius
    }
    
    fn area(&self) -> f64 {
        // TODO: Calculate circle area: π * r²
        0.0 // Placeholder
    }
    
    fn perimeter(&self) -> f64 {
        // TODO: Calculate circle perimeter: 2 * π * r
        0.0 // Placeholder
    }
}

// TODO: Implement Draw for Rectangle
impl Draw for Rectangle {
    fn draw(&self) {
        // TODO: Draw rectangle with position and dimensions
    }
    
    fn area(&self) -> f64 {
        // TODO: Calculate rectangle area: width * height
        0.0 // Placeholder
    }
    
    fn perimeter(&self) -> f64 {
        // TODO: Calculate rectangle perimeter: 2 * (width + height)
        0.0 // Placeholder
    }
}

// TODO: Implement Draw for Triangle
impl Draw for Triangle {
    fn draw(&self) {
        // TODO: Draw triangle with position and dimensions
    }
    
    fn area(&self) -> f64 {
        // TODO: Calculate triangle area: 0.5 * base * height
        0.0 // Placeholder
    }
    
    fn perimeter(&self) -> f64 {
        // TODO: Calculate triangle perimeter: base + 2 * side_length
        // For simplicity, assume isosceles triangle
        0.0 // Placeholder
    }
}

// TODO: Implement function that works with any Draw-able shape
fn draw_shape(shape: &dyn Draw) {
    // TODO: Call draw method and display area/perimeter
}

fn compare_shapes<T: Draw>(shape1: &T, shape2: &T) {
    // TODO: Compare areas and perimeters
    // TODO: Print which has larger area
}

fn main() {
    let shapes: Vec<Box<dyn Draw>> = vec![
        Box::new(Circle { x: 10.0, y: 10.0, radius: 5.0 }),
        Box::new(Rectangle { x: 20.0, y: 20.0, width: 10.0, height: 5.0 }),
        Box::new(Triangle { x: 30.0, y: 30.0, base: 8.0, height: 6.0 }),
    ];
    
    // TODO: Draw all shapes using the trait
    for shape in &shapes {
        // Call draw_shape function
    }
    
    // TODO: Compare some shapes
    // Compare circle vs rectangle
    // Compare rectangle vs triangle
}
```

#### 🎯 Learning Objectives

✅ Define **trait with methods and default implementations**
✅ Implement **trait for multiple types**
✅ Use **trait bounds** for generic functions
✅ Work with **trait objects** for runtime polymorphism

#### 💡 Hints

- Use `std::f64::consts::PI` for circle calculations
- For triangle perimeter, you can assume isosceles: `base + 2 * sqrt((base/2)² + height²)`
- Use `dyn Draw` for trait objects when you need heterogeneous collections
- For generic functions, use trait bounds: `T: Draw`

#### 🚀 Challenge Requirements

1. All calculations should be **mathematically correct**
2. Draw methods should display **informative output**
3. Generic functions should work with **any Draw-able type**
4. Code should be **well-structured and readable**

> **Think about geometric formulas and how to make the trait expressive!**

---

## Exercise 1 Solution

### ✅ Solution: Complete Shape Drawing System

#### 🔧 Full Implementation

```rust
use std::fmt;
use std::f64::consts::PI;

trait Draw {
    fn draw(&self) {
        println!("Drawing shape...");
    }
    
    fn area(&self) -> f64 {
        0.0
    }
    
    fn perimeter(&self) -> f64 {
        0.0
    }
}

#[derive(Debug)]
struct Circle {
    x: f64,
    y: f64,
    radius: f64,
}

#[derive(Debug)]
struct Rectangle {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Debug)]
struct Triangle {
    x: f64,
    y: f64,
    base: f64,
    height: f64,
}

impl Draw for Circle {
    fn draw(&self) {
        println!("Drawing Circle at ({:.1}, {:.1}) with radius {:.1}", 
                 self.x, self.y, self.radius);
    }
    
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
    
    fn perimeter(&self) -> f64 {
        2.0 * PI * self.radius
    }
}

impl Draw for Rectangle {
    fn draw(&self) {
        println!("Drawing Rectangle at ({:.1}, {:.1}) with size {:.1}x{:.1}", 
                 self.x, self.y, self.width, self.height);
    }
    
    fn area(&self) -> f64 {
        self.width * self.height
    }
    
    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
}

impl Draw for Triangle {
    fn draw(&self) {
        println!("Drawing Triangle at ({:.1}, {:.1}) with base {:.1}, height {:.1}", 
                 self.x, self.y, self.base, self.height);
    }
    
    fn area(&self) -> f64 {
        0.5 * self.base * self.height
    }
    
    fn perimeter(&self) -> f64 {
        // Isosceles triangle: base + 2 * equal sides
        let side = (self.base / 2.0).powi(2) + self.height.powi(2);
        let equal_side = side.sqrt();
        self.base + 2.0 * equal_side
    }
}

fn draw_shape(shape: &dyn Draw) {
    shape.draw();
    println!("  Area: {:.2}", shape.area());
    println!("  Perimeter: {:.2}", shape.perimeter());
    println!("---");
}

fn compare_shapes<T: Draw>(shape1: &T, shape2: &T) {
    println!("Comparing shapes:");
    
    let area1 = shape1.area();
    let area2 = shape2.area();
    
    if area1 > area2 {
        println!("  First shape has larger area ({:.2} > {:.2})", area1, area2);
    } else if area2 > area1 {
        println!("  Second shape has larger area ({:.2} > {:.2})", area2, area1);
    } else {
        println!("  Both shapes have equal area ({:.2})", area1);
    }
    
    let perimeter1 = shape1.perimeter();
    let perimeter2 = shape2.perimeter();
    
    if perimeter1 > perimeter2 {
        println!("  First shape has larger perimeter ({:.2} > {:.2})", perimeter1, perimeter2);
    } else if perimeter2 > perimeter1 {
        println!("  Second shape has larger perimeter ({:.2} > {:.2})", perimeter2, perimeter1);
    } else {
        println!("  Both shapes have equal perimeter ({:.2})", perimeter1);
    }
}

fn main() {
    let shapes: Vec<Box<dyn Draw>> = vec![
        Box::new(Circle { x: 10.0, y: 10.0, radius: 5.0 }),
        Box::new(Rectangle { x: 20.0, y: 20.0, width: 10.0, height: 5.0 }),
        Box::new(Triangle { x: 30.0, y: 30.0, base: 8.0, height: 6.0 }),
    ];
    
    for shape in &shapes {
        draw_shape(shape.as_ref());
    }
    
    let circle = Circle { x: 10.0, y: 10.0, radius: 5.0 };
    let rectangle = Rectangle { x: 20.0, y: 20.0, width: 10.0, height: 5.0 };
    
    compare_shapes(&circle, &rectangle);
    
    let rect = Rectangle { x: 20.0, y: 20.0, width: 10.0, height: 5.0 };
    let triangle = Triangle { x: 30.0, y: 30.0, base: 8.0, height: 6.0 };
    
    compare_shapes(&rect, &triangle);
}
```

#### 🧠 Key Concepts Explained

1. **Trait with Default Methods**:
   ```rust
   trait Draw {
       fn draw(&self) { /* ... */ }
       fn area(&self) -> f64 { 0.0 }
   }
   ```
   - **Default implementations** for optional behavior
   - **Can be overridden** by implementing types
   - **Reduces boilerplate** for simple implementations

2. **Geometric Calculations**:
   ```rust
   fn area(&self) -> f64 {
       PI * self.radius * self.radius  // πr²
   }
   ```
   - **Mathematical formulas** implemented correctly
   - **Type-safe** calculations using f64
   - **Consistent units** (area, perimeter)

3. **Generic Trait Bounds**:
   ```rust
   fn compare_shapes<T: Draw>(shape1: &T, shape2: &T)
   ```
   - **Compile-time polymorphism** - no runtime overhead
   - **Type constraints** ensure methods exist
   - **Zero-cost abstractions**

4. **Trait Objects**:
   ```rust
   shapes: Vec<Box<dyn Draw>>
   ```
   - **Runtime polymorphism** - different types in same collection
   - **Dynamic dispatch** through vtable
   - **Flexibility** with slight performance cost

#### 💡 Why This Solution Works

```mermaid
graph TD
    A[Trait Definition] --> B[Method Signatures]
    B --> C[Default Implementations]
    
    D[Implementations] --> E[Circle]
    D --> F[Rectangle]
    D --> G[Triangle]
    
    E --> H[Geometric Math]
    F --> H
    G --> H
    
    H --> I[Area & Perimeter]
    I --> J[Output]
    
    K[Usage] --> L[Trait Objects]
    K --> M[Generic Functions]
    
    L --> N[Homogeneous Collection]
    M --> O[Static Dispatch]
    
    style J fill:#90EE90
```

- **Shared Interface**: All shapes implement same trait
- **Mathematical Accuracy**: Correct geometric formulas
- **Flexible Usage**: Works with both trait objects and generics
- **Extensible**: Easy to add new shape types

#### 🚀 Trait Best Practices

| Pattern | Use Case | Example |
|---------|-----------|---------|
| **Default Methods** | Common behavior | `trait Display { default fn fmt */ }` |
| **Associated Types** | Iterator items | `trait Iterator { type Item; }` |
| **Generic Bounds** | Constraints | `fn foo<T: Display>(item: T)` |
| **Trait Objects** | Heterogeneous collections | `Vec<Box<dyn Draw>>` |
| **Operator Overloading** | Custom behavior | `impl Add for Point` |

---

## Exercise 2 - Advanced Trait Patterns

### 🎯 Exercise: Implement Collection System

#### 📝 Problem Statement

Create a **collection system** with advanced trait features:

```rust
use std::fmt;
use std::collections::HashMap;

// TODO: Define collection traits
trait Collection<T> {
    // Define associated type for iteration
    type Item;
    
    // TODO: Define methods
    fn add(&mut self, item: T) -> Result<(), CollectionError>;
    fn remove(&mut self, index: usize) -> Option<T>;
    fn get(&self, index: usize) -> Option<&T>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
    fn clear(&mut self);
    
    // TODO: Define iteration support
    fn iter(&self) -> Box<dyn Iterator<Item = Self::Item>>;
}

// TODO: Define search trait
trait Searchable<T> {
    fn find(&self, predicate: impl Fn(&T) -> bool) -> Option<&T>;
    fn find_all(&self, predicate: impl Fn(&T) -> bool) -> Vec<&T>;
    fn contains(&self, item: &T) -> bool
    where
        T: PartialEq;
}

// TODO: Define error type
#[derive(Debug, PartialEq)]
enum CollectionError {
    Full,
    InvalidIndex(usize),
    Duplicate,
}

impl std::fmt::Display for CollectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            CollectionError::Full => write!(f, "Collection is full"),
            CollectionError::InvalidIndex(idx) => write!(f, "Invalid index: {}", idx),
            CollectionError::Duplicate => write!(f, "Duplicate item"),
        }
    }
}

#[derive(Debug, Clone)]
struct FixedSizeVec<T> {
    data: Vec<Option<T>>,
    max_size: usize,
}

#[derive(Debug)]
struct HashMapCollection<K, V> {
    data: HashMap<K, V>,
}

// TODO: Implement Collection for FixedSizeVec
impl<T: Clone> Collection<T> for FixedSizeVec<T> {
    type Item = T;
    
    fn add(&mut self, item: T) -> Result<(), CollectionError> {
        // TODO: Add item to first empty slot
        // Return Full error if no space available
        Err(CollectionError::Full) // Placeholder
    }
    
    fn remove(&mut self, index: usize) -> Option<T> {
        // TODO: Remove item at index and set slot to None
        None // Placeholder
    }
    
    fn get(&self, index: usize) -> Option<&T> {
        // TODO: Return reference to item at index
        None // Placeholder
    }
    
    fn len(&self) -> usize {
        // TODO: Count non-None items
        0 // Placeholder
    }
    
    fn is_empty(&self) -> bool {
        // TODO: Return true if no items
        false // Placeholder
    }
    
    fn clear(&mut self) {
        // TODO: Set all slots to None
    }
    
    fn iter(&self) -> Box<dyn Iterator<Item = Self::Item>> {
        // TODO: Return iterator over non-None items
        Box::new(std::iter::empty()) // Placeholder
    }
}

// TODO: Implement Searchable for FixedSizeVec
impl<T: Clone + PartialEq> Searchable<T> for FixedSizeVec<T> {
    fn find(&self, predicate: impl Fn(&T) -> bool) -> Option<&T> {
        // TODO: Find first item matching predicate
        None // Placeholder
    }
    
    fn find_all(&self, predicate: impl Fn(&T) -> bool) -> Vec<&T> {
        // TODO: Find all items matching predicate
        Vec::new() // Placeholder
    }
    
    fn contains(&self, item: &T) -> bool {
        // TODO: Check if item exists in collection
        false // Placeholder
    }
}

fn main() {
    let mut vec_collection = FixedSizeVec {
        data: vec![None, None, None, None, None],
        max_size: 5,
    };
    
    // TODO: Test the collection
    // Add items and test operations
    
    // TODO: Test search functionality
    // Find items matching different conditions
}
```

#### 🎯 Learning Objectives

✅ Define **traits with associated types**
✅ Implement **traits for custom data structures**
✅ Create **trait bounds** and **generic implementations**
✅ Use **closure parameters** in trait methods
✅ Implement **iterator pattern** for collections

#### 💡 Hints

- Use `iter().enumerate()` for indexed access in iterators
- For `find()` methods, use `iter().find(predicate)`
- For `iter()` method, filter out `None` values with `flatten()`
- Use `any()` and `all()` iterator methods for `contains()`
- Remember to handle edge cases: empty collection, full collection, invalid indices

#### 🚀 Challenge Requirements

1. All methods should **handle edge cases** properly
2. Collection should maintain **consistency** (no duplicates, proper capacity)
3. Search methods should be **efficient** and correct
4. Iterator should yield **only valid items**

---

## Exercise 2 Solution & Proposed Exercises

### ✅ Solution: Complete Collection System

#### 🔧 Full Implementation

```rust
use std::fmt;
use std::collections::HashMap;

trait Collection<T> {
    type Item;
    
    fn add(&mut self, item: T) -> Result<(), CollectionError>;
    fn remove(&mut self, index: usize) -> Option<T>;
    fn get(&self, index: usize) -> Option<&T>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
    fn clear(&mut self);
    
    fn iter(&self) -> Box<dyn Iterator<Item = Self::Item>>;
}

trait Searchable<T> {
    fn find(&self, predicate: impl Fn(&T) -> bool) -> Option<&T>;
    fn find_all(&self, predicate: impl Fn(&T) -> bool) -> Vec<&T>;
    fn contains(&self, item: &T) -> bool
    where
        T: PartialEq;
}

#[derive(Debug, PartialEq)]
enum CollectionError {
    Full,
    InvalidIndex(usize),
    Duplicate,
}

impl std::fmt::Display for CollectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            CollectionError::Full => write!(f, "Collection is full"),
            CollectionError::InvalidIndex(idx) => write!(f, "Invalid index: {}", idx),
            CollectionError::Duplicate => write!(f, "Duplicate item"),
        }
    }
}

#[derive(Debug, Clone)]
struct FixedSizeVec<T> {
    data: Vec<Option<T>>,
    max_size: usize,
}

impl<T: Clone> Collection<T> for FixedSizeVec<T> {
    type Item = T;
    
    fn add(&mut self, item: T) -> Result<(), CollectionError> {
        // Check for duplicate
        if self.contains(&item) {
            return Err(CollectionError::Duplicate);
        }
        
        // Find first empty slot
        if let Some(slot) = self.data.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(item);
            Ok(())
        } else {
            Err(CollectionError::Full)
        }
    }
    
    fn remove(&mut self, index: usize) -> Option<T> {
        if index >= self.data.len() {
            return None;
        }
        
        self.data[index].take()
    }
    
    fn get(&self, index: usize) -> Option<&T> {
        if index >= self.data.len() {
            return None;
        }
        
        self.data[index].as_ref()
    }
    
    fn len(&self) -> usize {
        self.data.iter().filter(|item| item.is_some()).count()
    }
    
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    
    fn clear(&mut self) {
        for slot in &mut self.data {
            *slot = None;
        }
    }
    
    fn iter(&self) -> Box<dyn Iterator<Item = Self::Item>> {
        Box::new(
            self.data.iter()
                .filter_map(|item| item.as_ref())
                .cloned()
        )
    }
}

impl<T: Clone + PartialEq> Searchable<T> for FixedSizeVec<T> {
    fn find(&self, predicate: impl Fn(&T) -> bool) -> Option<&T> {
        self.data.iter()
            .filter_map(|item| item.as_ref())
            .find(|item| predicate(item))
    }
    
    fn find_all(&self, predicate: impl Fn(&T) -> bool) -> Vec<&T> {
        self.data.iter()
            .filter_map(|item| item.as_ref())
            .filter(|item| predicate(item))
            .collect()
    }
    
    fn contains(&self, item: &T) -> bool {
        self.data.iter()
            .filter_map(|slot| slot.as_ref())
            .any(|existing| existing == item)
    }
}

fn main() {
    let mut vec_collection = FixedSizeVec {
        data: vec![None, None, None, None, None],
        max_size: 5,
    };
    
    println!("Initial collection: {:?}", vec_collection);
    println!("Length: {}", vec_collection.len());
    println!("Is empty: {}", vec_collection.is_empty());
    
    // Test adding items
    vec_collection.add(10).unwrap();
    vec_collection.add(20).unwrap();
    vec_collection.add(30).unwrap();
    
    println!("After adding items:");
    for (i, item) in vec_collection.iter().enumerate() {
        println!("  [{}]: {}", i, item);
    }
    
    // Test search
    let even = vec_collection.find(|&x| x % 2 == 0);
    println!("First even number: {:?}", even);
    
    let all_greater_than_15 = vec_collection.find_all(|&x| x > 15);
    println!("All > 15: {:?}", all_greater_than_15);
    
    // Test contains
    println!("Contains 20: {}", vec_collection.contains(&20));
    println!("Contains 99: {}", vec_collection.contains(&99));
    
    // Test removal
    let removed = vec_collection.remove(1);
    println!("Removed item at index 1: {:?}", removed);
    
    println!("Final collection:");
    for (i, item) in vec_collection.iter().enumerate() {
        println!("  [{}]: {}", i, item);
    }
    
    // Test full collection
    vec_collection.add(40).unwrap();
    vec_collection.add(50).unwrap();
    
    match vec_collection.add(60) {
        Ok(()) => println!("Added 60 successfully"),
        Err(e) => println!("Failed to add 60: {}", e),
    }
}
```

#### 🧠 Advanced Trait Concepts

1. **Associated Types**:
   ```rust
   trait Collection<T> {
       type Item;
       fn iter(&self) -> Box<dyn Iterator<Item = Self::Item>>;
   }
   ```
   - **Type-level information** about implementations
   - **Flexibility** for different iterator types
   - **Compile-time resolution** of associated types

2. **Generic Trait Bounds with Closures**:
   ```rust
   fn find(&self, predicate: impl Fn(&T) -> bool) -> Option<&T>
   ```
   - **Higher-order functions** in trait methods
   - **Closure parameters** with inferred types
   - **Flexible search** behavior

3. **Complex Iterator Implementation**:
   ```rust
   Box::new(self.data.iter().filter_map(|item| item.as_ref()).cloned())
   ```
   - **Iterator chaining** for complex operations
   - **Type transformation** from `Option<T>` to `T`
   - **Box<dyn Iterator>** for trait object return

4. **Error Handling in Traits**:
   ```rust
   fn add(&mut self, item: T) -> Result<(), CollectionError>
   ```
   - **Explicit failure modes** in trait methods
   - **Custom error types** for domain-specific problems
   - **Graceful error propagation**

### 🚀 Proposed Exercises

#### Exercise A: Serialization Trait

```rust
trait Serializable {
    fn serialize(&self) -> Vec<u8>;
    fn deserialize(data: &[u8]) -> Result<Self, SerializationError>
    where
        Self: Sized;
}

#[derive(Debug)]
enum SerializationError {
    InvalidFormat,
    TruncatedData,
    ChecksumMismatch,
}

impl Serializable for String {
    fn serialize(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }
    
    fn deserialize(data: &[u8]) -> Result<Self, SerializationError> {
        String::from_utf8(data.to_vec()).map_err(|_| SerializationError::InvalidFormat)
    }
}
```

#### Exercise B: Observable Pattern

```rust
trait Observable<T> {
    fn subscribe(&mut self, observer: Box<dyn Observer<T>>);
    fn unsubscribe(&mut self, observer_id: usize);
    fn notify(&self, value: &T);
}

trait Observer<T> {
    fn on_notify(&self, value: &T);
}

struct EventPublisher<T> {
    observers: Vec<(usize, Box<dyn Observer<T>>)>,
    next_id: usize,
}

impl<T> Observable<T> for EventPublisher<T> {
    fn subscribe(&mut self, observer: Box<dyn Observer<T>>) {
        self.observers.push((self.next_id, observer));
        self.next_id += 1;
    }
    
    fn notify(&self, value: &T) {
        for (_, observer) in &self.observers {
            observer.on_notify(value);
        }
    }
}
```

#### Exercise C: Builder Trait Pattern

```rust
trait Builder<T> {
    type Output;
    fn build(self) -> Result<Self::Output, BuilderError>;
    fn reset(&mut self);
}

trait BuilderError: std::fmt::Display {}

struct HttpQueryBuilder {
    url: Option<String>,
    method: Option<String>,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

impl Builder<HttpRequest> for HttpQueryBuilder {
    type Output = HttpRequest;
    
    fn build(self) -> Result<Self::Output, BuilderError> {
        // Validate and build HTTP request
    }
    
    fn reset(&mut self) {
        self.url = None;
        self.method = None;
        self.headers.clear();
        self.body = None;
    }
}
```

---

## 🎓 Summary: Trait Mastery

✅ **Trait Definitions**: Shared behavior interfaces with methods and associated types
✅ **Implementation**: Custom behavior for user-defined types
✅ **Generic Programming**: Trait bounds for flexible, type-safe code
✅ **Trait Objects**: Runtime polymorphism with dynamic dispatch
✅ **Advanced Patterns**: Operator overloading, iterators, builders

**Traits enable powerful abstractions while maintaining Rust's performance and safety guarantees!** 🦀