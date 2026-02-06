# 🏗️ Topic 6: Structs - Custom Data Structures

---

## Slide 1/7: Struct Fundamentals

### 🎯 What are Structs?

Structs are **custom data types** that let you group related values together into named fields. They're the primary way to create data structures in Rust.

#### Basic Struct Syntax 🏗️

```rust
struct User {
    username: String,
    email: String,
    age: u32,
    active: bool,
}
```

### 📜 Types of Structs

```mermaid
graph TD
    A[Struct Types] --> B[Classic Structs]
    A --> C[Tuple Structs]
    A --> D[Unit Structs]
    
    B --> E[Named fields]
    B --> F[Most common]
    
    C --> G[Anonymous fields]
    C --> H[Field numbers: .0, .1, .2]
    
    D --> I[No fields]
    D --> J[Marker types]
    
    style F fill:#98FB98
```

### 🚀 Why Structs Matter

| **Primitive Types** | **Struct Approach** |
|-------------------|-------------------|
| ❌ Separate variables | ✅ Grouped data |
| ❌ No relationship context | ✅ Clear relationships |
| ❌ Hard to maintain | ✅ Easy to extend |
| ❌ No methods | ✅ Behavior with data |

### 💡 Real-World Struct Examples

#### User Profile
```rust
struct User {
    id: u64,
    username: String,
    email: String,
    created_at: chrono::DateTime<chrono::Utc>,
    last_login: Option<chrono::DateTime<chrono::Utc>>,
}
```

#### Configuration
```rust
struct DatabaseConfig {
    host: String,
    port: u16,
    max_connections: u32,
    timeout_ms: u64,
    ssl_enabled: bool,
}
```

#### Geometric Shape
```rust
struct Rectangle {
    width: f64,
    height: f64,
    color: Color,
}

struct Color {
    red: u8,
    green: u8,
    blue: u8,
    alpha: u8,
}
```

### 🎯 Key Benefits

✅ **Data Organization**: Related data grouped logically
✅ **Type Safety**: Compile-time guarantees about structure
✅ **Memory Layout**: Efficient field arrangement
✅ **Methods**: Behavior attached to data
✅ **Derivation**: Auto-implement common traits

> **"Structs are the building blocks of your program's data architecture."**

---

## Slide 2/7: Struct Methods & Memory Layout

### 🔧 Struct Methods

Methods let you **attach behavior** to your structs:

```rust
impl Rectangle {
    // Associated function (static method)
    fn new(width: f64, height: f64) -> Self {
        Rectangle { width, height }
    }
    
    // Instance method
    fn area(&self) -> f64 {
        self.width * self.height
    }
    
    // Mutable method
    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }
}
```

### 🧠 Memory Layout Visualization

```mermaid
graph TB
    subgraph "Memory Organization"
        A[Rectangle Struct]
        A --> B[width: f64<br/>8 bytes]
        A --> C[height: f64<br/>8 bytes]
        A --> D[color: Color<br/>4 bytes]
        
        B --> E[Offset: 0]
        C --> F[Offset: 8]
        D --> G[Offset: 16]
        
        style B fill:#FFB6C1
        style C fill:#98FB98
        style D fill:#87CEEB
    end
    
    subgraph "Total Size"
        H[20 bytes total]
        H --> I[Aligned to 24 bytes]
    end
```

### 📊 Field Visibility & Access

#### Public vs Private Fields
```rust
mod my_module {
    pub struct PublicStruct {
        pub public_field: i32,  // Accessible outside module
        private_field: String,    // Only accessible inside module
    }
    
    impl PublicStruct {
        pub fn new() -> Self {
            PublicStruct {
                public_field: 42,
                private_field: "secret".to_string(),
            }
        }
    }
}
```

#### Field Access Patterns
```rust
// Direct field access
let width = rect.width;

// Method access (recommended)
let area = rect.area();

// Chaining methods
let scaled_area = rect.clone()
    .scale(2.0)
    .area();
```

### 🔄 Struct Instantiation Patterns

#### Classic Syntax
```rust
let user = User {
    username: String::from("alice"),
    email: String::from("alice@example.com"),
    age: 30,
    active: true,
};
```

#### Update Syntax
```rust
let user2 = User {
    email: String::from("alice@newdomain.com"),
    ..user  // Copy remaining fields from user
};
```

#### Functional Builder Pattern
```rust
User::new()
    .with_username("alice")
    .with_email("alice@example.com")
    .with_age(30)
    .active();
```

### 📈 Performance Considerations

#### Copy vs Clone
```rust
#[derive(Copy, Clone)]
struct Point { x: f64, y: f64 }  // Small, trivial to copy

struct LargeData { 
    vec: Vec<String>,
    map: HashMap<String, i32>,
}  // Large, expensive to clone
```

#### Memory Alignment
```rust
struct Optimized {
    a: u8,      // 1 byte
    b: u8,      // 1 byte
    c: u8,      // 1 byte
    _padding: u8, // 1 byte (for alignment)
    d: u32,     // 4 bytes (aligned)
} // Total: 8 bytes (optimally aligned)
```

> **Understanding struct layout helps write efficient and performant code!**

---

## Slide 3/7: Sample Code - Structs in Action

### 🎪 Live Coding Examples

#### Example 1: Basic Struct with Methods

```rust
#[derive(Debug, Clone)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    fn new(width: f64, height: f64) -> Self {
        Rectangle { width, height }
    }
    
    fn area(&self) -> f64 {
        self.width * self.height
    }
    
    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
    
    fn can_fit(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }
    
    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }
    
    fn is_square(&self) -> bool {
        (self.width - self.height).abs() < f64::EPSILON
    }
}

fn main() {
    let mut rect1 = Rectangle::new(10.0, 20.0);
    let rect2 = Rectangle::new(5.0, 15.0);
    
    println!("Rect1 area: {}", rect1.area());
    println!("Rect1 perimeter: {}", rect1.perimeter());
    println!("Rect1 is square: {}", rect1.is_square());
    
    println!("Rect2 fits in rect1: {}", rect1.can_fit(&rect2));
    
    rect1.scale(2.0);
    println!("Scaled rect1 area: {}", rect1.area());
}
```

#### Example 2: User Management System

```rust
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
struct User {
    id: u64,
    username: String,
    email: String,
    age: u8,
    created_at: u64,
    last_login: Option<u64>,
}

impl User {
    fn new(id: u64, username: String, email: String, age: u8) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        User {
            id,
            username,
            email,
            age,
            created_at: now,
            last_login: None,
        }
    }
    
    fn login(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.last_login = Some(now);
    }
    
    fn is_online(&self) -> bool {
        if let Some(last_login) = self.last_login {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            now - last_login < 300 // Online if logged in within 5 minutes
        } else {
            false
        }
    }
    
    fn can_drink(&self) -> bool {
        self.age >= 21
    }
    
    fn display_name(&self) -> String {
        format!("{} ({})", self.username, self.age)
    }
    
    fn update_email(&mut self, new_email: String) {
        self.email = new_email;
    }
}

fn main() {
    let mut user = User::new(1, "alice".to_string(), "alice@example.com".to_string(), 25);
    
    println!("User: {:?}", user);
    println!("Display name: {}", user.display_name());
    println!("Can drink: {}", user.can_drink());
    println!("Is online: {}", user.is_online());
    
    user.login();
    println!("After login - Is online: {}", user.is_online());
    
    user.update_email("alice@newdomain.com".to_string());
    println!("Updated user: {:?}", user);
}
```

#### Example 3: Tuple and Unit Structs

```rust
// Tuple struct for newtype pattern
#[derive(Debug, PartialEq)]
struct Meters(f64);

#[derive(Debug, PartialEq)]
struct Kilometers(f64);

impl Meters {
    fn new(value: f64) -> Self {
        Meters(value)
    }
    
    fn to_kilometers(&self) -> Kilometers {
        Kilometers(self.0 / 1000.0)
    }
}

impl Kilometers {
    fn new(value: f64) -> Self {
        Kilometers(value)
    }
    
    fn to_meters(&self) -> Meters {
        Meters(self.0 * 1000.0)
    }
}

// Unit struct as marker type
#[derive(Debug)]
struct ProcessId;

#[derive(Debug)]
struct Process {
    _id: ProcessId,
    name: String,
    memory_usage: u64,
}

impl Process {
    fn new(name: String) -> Self {
        Process {
            _id: ProcessId,
            name,
            memory_usage: 0,
        }
    }
    
    fn allocate_memory(&mut self, bytes: u64) {
        self.memory_usage += bytes;
    }
}

fn main() {
    let distance = Meters::new(5000.0);
    let distance_km = distance.to_kilometers();
    println!("5000 meters = {} kilometers", distance_km.0);
    
    let back_to_meters = distance_km.to_meters();
    assert_eq!(distance, back_to_meters);
    
    let mut process = Process::new("rustc".to_string());
    process.allocate_memory(1024 * 1024); // 1MB
    println!("Process: {:?}", process);
}
```

#### Example 4: Builder Pattern

```rust
#[derive(Debug, Clone)]
struct ServerConfig {
    host: String,
    port: u16,
    max_connections: u32,
    timeout: u64,
    use_ssl: bool,
}

impl ServerConfig {
    fn new() -> Self {
        ServerConfig {
            host: "localhost".to_string(),
            port: 8080,
            max_connections: 100,
            timeout: 30000,
            use_ssl: false,
        }
    }
    
    fn host(mut self, host: String) -> Self {
        self.host = host;
        self
    }
    
    fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }
    
    fn max_connections(mut self, max: u32) -> Self {
        self.max_connections = max;
        self
    }
    
    fn ssl(mut self, enabled: bool) -> Self {
        self.use_ssl = enabled;
        self
    }
    
    fn timeout(mut self, ms: u64) -> Self {
        self.timeout = ms;
        self
    }
    
    fn build(self) -> Self {
        // Validation could go here
        self
    }
    
    fn connection_url(&self) -> String {
        let protocol = if self.use_ssl { "https" } else { "http" };
        format!("{}://{}:{}", protocol, self.host, self.port)
    }
}

fn main() {
    let config = ServerConfig::new()
        .host("example.com".to_string())
        .port(443)
        .max_connections(1000)
        .ssl(true)
        .timeout(60000)
        .build();
    
    println!("Config: {:?}", config);
    println!("Connection URL: {}", config.connection_url());
}
```

#### Example 5: Struct with Lifetime Parameters

```rust
struct StringSlice<'a> {
    data: &'a str,
    start: usize,
    end: usize,
}

impl<'a> StringSlice<'a> {
    fn new(data: &'a str) -> Self {
        StringSlice {
            data,
            start: 0,
            end: data.len(),
        }
    }
    
    fn substring(&self, start: usize, end: usize) -> StringSlice<'a> {
        StringSlice {
            data: self.data,
            start,
            end: std::cmp::min(end, self.data.len()),
        }
    }
    
    fn as_str(&self) -> &'a str {
        &self.data[self.start..self.end]
    }
    
    fn len(&self) -> usize {
        self.end - self.start
    }
    
    fn is_empty(&self) -> bool {
        self.start >= self.end
    }
    
    fn trim(&self) -> StringSlice<'a> {
        let start = self.start + self.as_str().len() - self.as_str().trim_start().len();
        let end = self.end - (self.as_str().len() - self.as_str().trim_end().len());
        
        StringSlice {
            data: self.data,
            start,
            end,
        }
    }
}

fn main() {
    let text = "   Hello, World!   ";
    let slice = StringSlice::new(text);
    
    println!("Original: '{:}'", slice.as_str());
    println!("Length: {}", slice.len());
    
    let trimmed = slice.trim();
    println!("Trimmed: '{:}'", trimmed.as_str());
    println!("Trimmed length: {}", trimmed.len());
    
    let hello = trimmed.substring(0, 5);
    println!("First word: '{:}'", hello.as_str());
}
```

### 🔍 Advanced Struct Patterns

```rust
// Generic struct
#[derive(Debug)]
struct Container<T> {
    items: Vec<T>,
    capacity: usize,
}

impl<T> Container<T> {
    fn new() -> Self {
        Container {
            items: Vec::new(),
            capacity: 10,
        }
    }
    
    fn is_full(&self) -> bool {
        self.items.len() >= self.capacity
    }
}

// Struct with trait bounds
#[derive(Debug)]
struct OrderedCollection<T: Ord> {
    items: Vec<T>,
}

impl<T: Ord> OrderedCollection<T> {
    fn insert_sorted(&mut self, item: T) {
        let pos = self.items.binary_search(&item).unwrap_or_else(|x| x);
        self.items.insert(pos, item);
    }
}
```

**Structs provide the foundation for organizing and working with complex data!**

---

## Slide 4/7: Exercise 1 - Basic Struct Implementation

### 🎯 Exercise: Create Product Management System

#### 📝 Problem Statement

Implement a **product catalog** using structs with proper methods:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Product {
    id: u32,
    name: String,
    price: f64,
    category: ProductCategory,
    in_stock: bool,
    quantity: u32,
}

#[derive(Debug, Clone, PartialEq)]
enum ProductCategory {
    Electronics,
    Clothing,
    Books,
    Home,
    Other(String), // Custom category
}

impl Product {
    // TODO: Implement associated function
    fn new(id: u32, name: String, price: f64, category: ProductCategory) -> Self {
        Product {
            id,
            name,
            price,
            category,
            in_stock: true,
            quantity: 1,
        }
    }
    
    // TODO: Implement methods
    fn total_value(&self) -> f64 {
        // Calculate total value (price * quantity)
        0.0 // Placeholder
    }
    
    fn is_available(&self) -> bool {
        // Return true if in stock and quantity > 0
        false // Placeholder
    }
    
    fn apply_discount(&mut self, percentage: f64) {
        // Apply discount to price
        // Percentage is 0.0 to 1.0
    }
    
    fn add_stock(&mut self, amount: u32) {
        // Add to quantity, set in_stock to true
    }
    
    fn sell(&mut self, amount: u32) -> Result<(), String> {
        // Sell specified amount
        // Return error if not enough stock
        Ok(()) // Placeholder
    }
    
    fn display_info(&self) -> String {
        // Return formatted product information
        String::new() // Placeholder
    }
}

fn main() {
    let mut laptop = Product::new(
        1,
        "Laptop Pro".to_string(),
        999.99,
        ProductCategory::Electronics,
    );
    
    let mut book = Product::new(
        2,
        "Rust Programming".to_string(),
        29.99,
        ProductCategory::Books,
    );
    
    // Test methods
    println!("Laptop: {}", laptop.display_info());
    println!("Total value: ${:.2}", laptop.total_value());
    
    laptop.add_stock(5);
    println!("After adding stock: {}", laptop.display_info());
    
    match laptop.sell(2) {
        Ok(()) => println!("Sold 2 laptops"),
        Err(e) => println!("Sale failed: {}", e),
    }
    
    laptop.apply_discount(0.10); // 10% discount
    println!("After discount: {}", laptop.display_info());
    
    // Test custom category
    let custom_product = Product::new(
        3,
        "Handmade Crafts".to_string(),
        15.99,
        ProductCategory::Other("Art".to_string()),
    );
    
    println!("Custom category: {}", custom_product.display_info());
}
```

#### 🎯 Learning Objectives

✅ Define **structs with multiple field types**
✅ Implement **associated functions** for construction
✅ Create **instance methods** for behavior
✅ Handle **mutation** and **validation**
✅ Use **enums** as struct fields

#### 💡 Hints

- Use `self.price * self.quantity as f64` for total value
- Check both `in_stock` and `quantity > 0` for availability
- Apply discount with `self.price *= 1.0 - percentage`
- For `sell()`, check if `amount <= self.quantity`
- Use pattern matching for the category in display info

#### 🚀 Challenge Requirements

1. All methods should **handle edge cases** appropriately
2. Methods should **modify state** correctly
3. Display information should be **user-friendly**
4. Error messages should be **descriptive**

> **Think about real-world product management while implementing!**

---

## Slide 5/7: Exercise 1 Solution

### ✅ Solution: Complete Product Management System

#### 🔧 Full Implementation

```rust
#[derive(Debug, Clone, PartialEq)]
struct Product {
    id: u32,
    name: String,
    price: f64,
    category: ProductCategory,
    in_stock: bool,
    quantity: u32,
}

#[derive(Debug, Clone, PartialEq)]
enum ProductCategory {
    Electronics,
    Clothing,
    Books,
    Home,
    Other(String),
}

impl Product {
    fn new(id: u32, name: String, price: f64, category: ProductCategory) -> Self {
        Product {
            id,
            name,
            price,
            category,
            in_stock: true,
            quantity: 1,
        }
    }
    
    fn total_value(&self) -> f64 {
        self.price * self.quantity as f64
    }
    
    fn is_available(&self) -> bool {
        self.in_stock && self.quantity > 0
    }
    
    fn apply_discount(&mut self, percentage: f64) {
        if percentage >= 0.0 && percentage <= 1.0 {
            self.price *= 1.0 - percentage;
        }
    }
    
    fn add_stock(&mut self, amount: u32) {
        self.quantity += amount;
        self.in_stock = true;
    }
    
    fn sell(&mut self, amount: u32) -> Result<(), String> {
        if !self.in_stock {
            return Err("Product is out of stock".to_string());
        }
        
        if amount > self.quantity {
            return Err(format!(
                "Not enough stock. Available: {}, Requested: {}", 
                self.quantity, amount
            ));
        }
        
        self.quantity -= amount;
        if self.quantity == 0 {
            self.in_stock = false;
        }
        
        Ok(())
    }
    
    fn display_info(&self) -> String {
        let category_name = match &self.category {
            ProductCategory::Electronics => "Electronics",
            ProductCategory::Clothing => "Clothing",
            ProductCategory::Books => "Books",
            ProductCategory::Home => "Home",
            ProductCategory::Other(name) => name,
        };
        
        format!(
            "Product #{}: '{}' - {} - ${:.2} ({} in stock) - {}",
            self.id,
            self.name,
            self.price,
            self.quantity,
            category_name
        )
    }
}

fn main() {
    let mut laptop = Product::new(
        1,
        "Laptop Pro".to_string(),
        999.99,
        ProductCategory::Electronics,
    );
    
    let mut book = Product::new(
        2,
        "Rust Programming".to_string(),
        29.99,
        ProductCategory::Books,
    );
    
    println!("Laptop: {}", laptop.display_info());
    println!("Total value: ${:.2}", laptop.total_value());
    
    laptop.add_stock(5);
    println!("After adding stock: {}", laptop.display_info());
    
    match laptop.sell(2) {
        Ok(()) => println!("Sold 2 laptops"),
        Err(e) => println!("Sale failed: {}", e),
    }
    
    laptop.apply_discount(0.10); // 10% discount
    println!("After discount: {}", laptop.display_info());
    
    let custom_product = Product::new(
        3,
        "Handmade Crafts".to_string(),
        15.99,
        ProductCategory::Other("Art".to_string()),
    );
    
    println!("Custom category: {}", custom_product.display_info());
}
```

#### 🧠 Key Concepts Explained

1. **State Management**:
   ```rust
   if self.quantity == 0 {
       self.in_stock = false;
   }
   ```
   - **Consistent state** across related fields
   - **Business rules** enforced in methods
   - **Prevents invalid states**

2. **Validation in Methods**:
   ```rust
   if amount > self.quantity {
       return Err(format!("Not enough stock..."));
   }
   ```
   - **Early returns** for invalid operations
   - **Descriptive errors** with context
   - **Prevents data corruption**

3. **Enum Integration**:
   ```rust
   match &self.category {
       ProductCategory::Other(name) => name,
       // ... other variants
   }
   ```
   - **Pattern matching** for enum handling
   - **Type safety** with custom categories
   - **Extensible design** with `Other` variant

4. **Chaining Operations**:
   ```rust
   laptop.add_stock(5);
   laptop.sell(2)
   laptop.apply_discount(0.10);
   ```
   - **Sequential operations** modify state
   - **Each method** handles specific responsibility
   - **Method composition** for complex workflows

#### 💡 Why This Solution Works

```mermaid
graph TD
    A[Product State] --> B[Methods]
    
    B --> C[add_stock]
    B --> D[sell]
    B --> E[apply_discount]
    B --> F[display_info]
    
    C --> G[Update quantity & in_stock]
    D --> H[Validate & Update]
    E --> I[Modify price]
    F --> J[Format for display]
    
    G --> K[Consistent State]
    H --> K
    I --> K
    J --> K
    
    style K fill:#90EE90
```

- **Encapsulation**: Data and behavior grouped together
- **Validation**: All operations validated before state change
- **Error Handling**: Graceful failure with informative messages
- **Business Logic**: Real-world product management rules

#### 🚀 Struct Design Patterns

| Pattern | Use Case | Example |
|---------|-----------|---------|
| **Builder** | Complex construction | `ServerConfig::new().port(8080)` |
| **State Machine** | Changing states | `Process::new().allocate_memory()` |
| **Newtype Pattern** | Type safety | `Meters(f64)` vs. `f64` |
| **Validation Struct** | Input validation | `ValidatedEmail(String)` |

---

## Slide 6/7: Exercise 2 - Advanced Struct Patterns

### 🎯 Exercise: Implement Game Entity System

#### 📝 Problem Statement

Create a **game entity system** with inheritance-like behavior using structs:

```rust
#[derive(Debug, Clone)]
struct Position {
    x: f64,
    y: f64,
}

#[derive(Debug)]
struct Velocity {
    dx: f64,
    dy: f64,
}

// TODO: Define base entity struct
#[derive(Debug)]
struct Entity {
    // Define fields:
    // - id: u32
    // - position: Position
    // - velocity: Velocity
    // - health: f64
    // - entity_type: EntityType
}

#[derive(Debug, Clone)]
enum EntityType {
    Player { name: String, level: u8 },
    Enemy { enemy_type: EnemyType, damage: u8 },
    Item { item_type: ItemType, value: u32 },
    Projectile { damage: f64, range: f64 },
}

#[derive(Debug, Clone)]
enum EnemyType {
    Goblin,
    Orc,
    Dragon,
}

#[derive(Debug, Clone)]
enum ItemType {
    HealthPotion { healing: u8 },
    Weapon { damage: u8 },
    Armor { defense: u8 },
}

impl Entity {
    // TODO: Implement constructor
    fn new(id: u32, position: Position, entity_type: EntityType) -> Self {
        Entity {
            id,
            position,
            velocity: Velocity { dx: 0.0, dy: 0.0 },
            health: 100.0,
            entity_type,
        }
    }
    
    // TODO: Implement movement methods
    fn set_velocity(&mut self, velocity: Velocity) {
        // Set entity velocity
    }
    
    fn update_position(&mut self, dt: f64) {
        // Update position based on velocity and time delta
    }
    
    fn move_to(&mut self, position: Position) {
        // Instantly move to position
    }
    
    // TODO: Implement combat methods
    fn take_damage(&mut self, damage: f64) -> bool {
        // Apply damage, return true if destroyed
        false // Placeholder
    }
    
    fn heal(&mut self, amount: f64) {
        // Restore health, don't exceed maximum
    }
    
    fn is_alive(&self) -> bool {
        // Return true if health > 0
        false // Placeholder
    }
    
    // TODO: Implement utility methods
    fn distance_to(&self, other: &Entity) -> f64 {
        // Calculate Euclidean distance to another entity
        0.0 // Placeholder
    }
    
    fn is_within_range(&self, other: &Entity, range: f64) -> bool {
        // Check if other entity is within range
        false // Placeholder
    }
    
    fn describe(&self) -> String {
        // Return description based on entity type and state
        String::new() // Placeholder
    }
}

fn main() {
    let mut player = Entity::new(
        1,
        Position { x: 0.0, y: 0.0 },
        EntityType::Player { 
            name: "Hero".to_string(), 
            level: 5 
        },
    );
    
    let mut enemy = Entity::new(
        2,
        Position { x: 5.0, y: 0.0 },
        EntityType::Enemy { 
            enemy_type: EnemyType::Goblin, 
            damage: 10 
        },
    );
    
    let health_potion = Entity::new(
        3,
        Position { x: 2.5, y: 2.5 },
        EntityType::Item { 
            item_type: ItemType::HealthPotion { healing: 25 }, 
            value: 50 
        },
    );
    
    println!("Player: {}", player.describe());
    println!("Enemy: {}", enemy.describe());
    println!("Potion: {}", health_potion.describe());
    
    // Test movement
    player.set_velocity(Velocity { dx: 2.0, dy: 0.0 });
    player.update_position(1.0); // Move for 1 second
    
    println!("Player after movement: {}", player.describe());
    println!("Distance to enemy: {:.2}", player.distance_to(&enemy));
    println!("Enemy within range: {}", player.is_within_range(&enemy, 10.0));
    
    // Test combat
    player.take_damage(20.0);
    println!("Player after damage: {}", player.describe());
    
    player.heal(30.0);
    println!("Player after healing: {}", player.describe());
}
```

#### 🎯 Learning Objectives

✅ Create **complex struct hierarchies**
✅ Use **enums** for polymorphic behavior
✅ Implement **physics calculations**
✅ Handle **game state** and **validation**
✅ Create **utility methods** for entities

#### 💡 Hints

- Use `((x2-x1).powi(2) + (y2-y1).powi(2)).sqrt()` for distance
- For health clamping, use `max_health.min(current + amount)`
- Pattern match on `&self.entity_type` for type-specific behavior
- Use `dt` (delta time) for smooth movement: `position += velocity * dt`

#### 🚀 Challenge Requirements

1. All methods should handle **entity-specific logic**
2. Movement should be **frame-rate independent**
3. Combat should have **proper bounds checking**
4. Descriptions should be **detailed and informative**

---

## Slide 7/7: Exercise 2 Solution & Proposed Exercises

### ✅ Solution: Complete Game Entity System

#### 🔧 Full Implementation

```rust
#[derive(Debug, Clone)]
struct Position {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone)]
struct Velocity {
    dx: f64,
    dy: f64,
}

#[derive(Debug)]
struct Entity {
    id: u32,
    position: Position,
    velocity: Velocity,
    health: f64,
    entity_type: EntityType,
}

#[derive(Debug, Clone)]
enum EntityType {
    Player { name: String, level: u8 },
    Enemy { enemy_type: EnemyType, damage: u8 },
    Item { item_type: ItemType, value: u32 },
    Projectile { damage: f64, range: f64 },
}

#[derive(Debug, Clone)]
enum EnemyType {
    Goblin,
    Orc,
    Dragon,
}

#[derive(Debug, Clone)]
enum ItemType {
    HealthPotion { healing: u8 },
    Weapon { damage: u8 },
    Armor { defense: u8 },
}

impl Entity {
    fn new(id: u32, position: Position, entity: EntityType) -> Self {
        Entity {
            id,
            position,
            velocity: Velocity { dx: 0.0, dy: 0.0 },
            health: 100.0,
            entity_type,
        }
    }
    
    fn set_velocity(&mut self, velocity: Velocity) {
        self.velocity = velocity;
    }
    
    fn update_position(&mut self, dt: f64) {
        self.position.x += self.velocity.dx * dt;
        self.position.y += self.velocity.dy * dt;
    }
    
    fn move_to(&mut self, position: Position) {
        self.position = position;
        self.velocity = Velocity { dx: 0.0, dy: 0.0 };
    }
    
    fn take_damage(&mut self, damage: f64) -> bool {
        self.health -= damage;
        self.health <= 0.0
    }
    
    fn heal(&mut self, amount: f64) {
        let max_health = self.get_max_health();
        self.health = (self.health + amount).min(max_health);
    }
    
    fn is_alive(&self) -> bool {
        self.health > 0.0
    }
    
    fn distance_to(&self, other: &Entity) -> f64 {
        let dx = other.position.x - self.position.x;
        let dy = other.position.y - self.position.y;
        (dx * dx + dy * dy).sqrt()
    }
    
    fn is_within_range(&self, other: &Entity, range: f64) -> bool {
        self.distance_to(other) <= range
    }
    
    fn describe(&self) -> String {
        match &self.entity_type {
            EntityType::Player { name, level } => {
                format!("Player '{}' (Lv.{}) at ({:.1}, {:.1}) - HP: {:.1}/{:.1}", 
                       name, level, self.position.x, self.position.y, 
                       self.health, self.get_max_health())
            }
            EntityType::Enemy { enemy_type, damage } => {
                format!("{:?} with {} damage at ({:.1}, {:.1}) - HP: {:.1}/{:.1}", 
                       enemy_type, damage, self.position.x, self.position.y, 
                       self.health, self.get_max_health())
            }
            EntityType::Item { item_type, value } => {
                match item_type {
                    ItemType::HealthPotion { healing } => {
                        format!("Health Potion (+{} HP) worth {} gold at ({:.1}, {:.1})", 
                               healing, value, self.position.x, self.position.y)
                    }
                    ItemType::Weapon { damage } => {
                        format!("Weapon ({} damage) worth {} gold at ({:.1}, {:.1})", 
                               damage, value, self.position.x, self.position.y)
                    }
                    ItemType::Armor { defense } => {
                        format!("Armor ({} defense) worth {} gold at ({:.1}, {:.1})", 
                               defense, value, self.position.x, self.position.y)
                    }
                }
            }
            EntityType::Projectile { damage, range } => {
                format!("Projectile ({} damage, {:.1} range) at ({:.1}, {:.1}) - HP: {:.1}/{:.1}", 
                       damage, range, self.position.x, self.position.y, 
                       self.health, self.get_max_health())
            }
        }
    }
}

impl Entity {
    fn get_max_health(&self) -> f64 {
        match &self.entity_type {
            EntityType::Player { level, .. } => 100.0 + (*level as f64) * 20.0,
            EntityType::Enemy { enemy_type, .. } => {
                match enemy_type {
                    EnemyType::Goblin => 50.0,
                    EnemyType::Orc => 80.0,
                    EnemyType::Dragon => 200.0,
                }
            }
            EntityType::Item { .. } => 1.0,
            EntityType::Projectile { .. } => 1.0,
        }
    }
}

fn main() {
    let mut player = Entity::new(
        1,
        Position { x: 0.0, y: 0.0 },
        EntityType::Player { 
            name: "Hero".to_string(), 
            level: 5 
        },
    );
    
    let mut enemy = Entity::new(
        2,
        Position { x: 5.0, y: 0.0 },
        EntityType::Enemy { 
            enemy_type: EnemyType::Goblin, 
            damage: 10 
        },
    );
    
    let health_potion = Entity::new(
        3,
        Position { x: 2.5, y: 2.5 },
        EntityType::Item { 
            item_type: ItemType::HealthPotion { healing: 25 }, 
            value: 50 
        },
    );
    
    println!("Player: {}", player.describe());
    println!("Enemy: {}", enemy.describe());
    println!("Potion: {}", health_potion.describe());
    
    player.set_velocity(Velocity { dx: 2.0, dy: 0.0 });
    player.update_position(1.0);
    
    println!("Player after movement: {}", player.describe());
    println!("Distance to enemy: {:.2}", player.distance_to(&enemy));
    println!("Enemy within range: {}", player.is_within_range(&enemy, 10.0));
    
    player.take_damage(20.0);
    println!("Player after damage: {}", player.describe());
    
    player.heal(30.0);
    println!("Player after healing: {}", player.describe());
}
```

#### 🧠 Advanced Struct Concepts

1. **Polymorphic Behavior**:
   ```rust
   match &self.entity_type {
       EntityType::Player { name, level } => { /* player-specific */ }
       EntityType::Enemy { enemy_type, damage } => { /* enemy-specific */ }
   }
   ```
   - **Enum-based polymorphism** without inheritance
   - **Type-specific behavior** through pattern matching
   - **Extensible design** with enum variants

2. **Physics Calculations**:
   ```rust
   self.position.x += self.velocity.dx * dt;
   ```
   - **Frame-rate independent** movement using delta time
   - **Vector math** for position updates
   - **Distance calculations** using Euclidean formula

3. **State Management**:
   ```rust
   self.health = (self.health + amount).min(max_health);
   ```
   - **Bounds checking** to prevent invalid states
   - **Maximum values** based on entity type
   - **Graceful state transitions**

4. **Rich Data Relationships**:
   ```rust
   struct Entity {
       position: Position,
       velocity: Velocity,
       entity_type: EntityType,
   }
   ```
   - **Composition over inheritance**
   - **Nested structs** for complex data
   - **Clear separation of concerns**

### 🚀 Proposed Exercises

#### Exercise A: Inventory System

```rust
#[derive(Debug)]
struct Inventory {
    items: Vec<Item>,
    max_weight: f64,
    current_weight: f64,
}

#[derive(Debug)]
struct Item {
    name: String,
    weight: f64,
    value: u32,
    stackable: bool,
    quantity: u32,
}

impl Inventory {
    fn add_item(&mut self, item: Item) -> Result<(), InventoryError>;
    fn remove_item(&mut self, name: &str) -> Option<Item>;
    fn get_total_value(&self) -> u32;
    fn can_add_weight(&self, weight: f64) -> bool;
}
```

#### Exercise B: Spatial Grid System

```rust
#[derive(Debug)]
struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<Option<T>>,
}

impl<T> Grid<T> {
    fn new(width: usize, height: usize) -> Self;
    fn get(&self, x: usize, y: usize) -> Option<&T>;
    fn set(&mut self, x: usize, y: usize, value: T) -> Option<()>;
    fn neighbors(&self, x: usize, y: usize) -> Vec<Option<&T>>;
    fn flood_fill(&mut self, x: usize, y: usize, new_value: T);
}
```

#### Exercise C: Component System

```rust
#[derive(Debug)]
struct Entity {
    id: u32,
    components: HashMap<ComponentId, Box<dyn Component>>,
}

trait Component {
    fn as_any(&self) -> &dyn std::any::Any;
}

#[derive(Debug)]
struct PositionComponent { x: f64, y: f64 }
#[derive(Debug)] 
struct HealthComponent { current: f64, max: f64 }
#[derive(Debug)]
struct RenderComponent { symbol: char, color: Color }

impl Component for PositionComponent { /* ... */ }
impl Component for HealthComponent { /* ... */ }
impl Component for RenderComponent { /* ... */ }

impl Entity {
    fn add_component<C: Component + 'static>(&mut self, component: C);
    fn get_component<C: Component + 'static>(&self) -> Option<&C>;
}
```

> **🎓 Next Topic**: Traits - Shared Behavior and Polymorphism

---

## 🎓 Summary: Struct Mastery

✅ **Data Organization**: Group related fields into logical units
✅ **Methods**: Attach behavior to data structures
✅ **Construction Patterns**: Builders, associated functions, update syntax
✅ **State Management**: Validate and maintain consistent state
✅ **Advanced Patterns**: Lifetimes, generics, composition over inheritance

**Structs provide the foundation for building robust and maintainable data structures!** 🦀