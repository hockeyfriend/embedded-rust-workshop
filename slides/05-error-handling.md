# ⚠️ Topic 5: Error Handling - Robust Programming

---

## Error Handling Fundamentals

### 🎯 Why Error Handling Matters

Error handling is **critical for reliable software**. Rust provides **compile-time guarantees** about error handling through its type system.

#### The Rust Philosophy 🦀

```rust
// Instead of:
// let result = might_fail(); // What happens if it fails?

// Rust requires:
let result = might_fail(); // Must handle both success and failure
match result {
    Ok(value) => handle_success(value),
    Err(error) => handle_error(error),
}
```

### 📜 Two Main Error Types

```mermaid
graph TD
    A[Error Handling] --> B[Option<T>]
    A --> C[Result<T, E>]
    
    B --> D[Value may or may not exist]
    B --> E[Used when absence is normal]
    
    C --> F[Operation may succeed or fail]
    C --> G[Used when failure is exceptional]
    
    style D fill:#98FB98
    style F fill:#FFB6C1
```

### 🚀 Error Handling Approaches

| **Traditional Languages** | **Rust Approach** |
|------------------------|-------------------|
| ❌ Null pointers | ✅ Option for absence |
| ❌ Exceptions | ✅ Result for failures |
| ❌ Error codes | ✅ Typed error information |
| ❌ Runtime panics | ✅ Compile-time checks |

### 💡 When to Use Each Type

#### Option<T> - Expected Absence
- **Finding in collection**: `vec.get(index)`
- **Parsing optional input**: `input.parse().ok()`
- **Configuration values**: Settings that may not exist

#### Result<T, E> - Potential Failure
- **File operations**: Reading/writing files
- **Network requests**: HTTP calls, database connections
- **User input validation**: Invalid formats, out-of-range values

### 🎯 Benefits of Rust Error Handling

✅ **Compile-time Safety**: Must handle all cases

✅ **Type Information**: Errors carry context

✅ **Composable**: Chain operations safely

✅ **No Hidden Control Flow**: Explicit error paths

> **"Rust doesn't have exceptions because they're essentially hidden gotos that make reasoning about code impossible."**

---

## Option<T> Deep Dive

### 🔑 Option<T> Explained

`Option<T>` represents a value that **may or may not be present**:

```rust
enum Option<T> {
    None,    // No value present
    Some(T),  // Value of type T present
}
```

### 🧠 Option Memory Layout

```mermaid
graph TB
    subgraph "Option Representation"
        A[None] --> B[Single byte: 0]
        C[Some T] --> D[Tag: 1 + Data T]
        
        style B fill:#FFB6C1
        style D fill:#98FB98
    end
    
    subgraph "Size Optimization"
        E[Option bool>] --> F[1 byte]
        G[Option u8>] --> H[2 bytes]
        I[Option String>] --> J[Pointer + tag]
    end
```

### 📊 Common Option Methods

#### Creating Options
```rust
let some_value: Option<i32> = Some(42);
let no_value: Option<i32> = None;

// From nullable operations
let maybe_char = s.chars().nth(5);  // Some if exists, None otherwise
```

#### Safe Extraction
```rust
let maybe_number = Some(42);

// unwrap_or - provide default
let number = maybe_number.unwrap_or(0);

// unwrap_or_else - compute default
let number = maybe_number.unwrap_or_else(|| compute_default());

// map - transform if Some
let doubled = maybe_number.map(|n| n * 2);

// and_then - chain operations
let result = maybe_number
    .and_then(|n| if n > 0 { Some(n * 2) } else { None });
```

#### Conditional Operations
```rust
let maybe_value = Some(10);

// if let - handle one case
if let Some(value) = maybe_value {
    println!("Got value: {}", value);
}

// while let - handle repeated cases
while let Some(value) = iterator.next() {
    process(value);
}
```

### 🔄 Option Flowchart

```mermaid
flowchart TD
    A[Option T>] --> B{Value?}
    
    B -->|Some T>| C[Transform with map]
    B -->|None| D[Default value]
    
    C --> E[Process Some case]
    D --> F[Process None case]
    
    E --> G[Continue operations]
    F --> H[Handle absence]
    
    style C fill:#90EE90
    style D fill:#FFB6C1
```

### 💡 Option Patterns in Practice

#### Array/Vector Access
```rust
let vec = vec![1, 2, 3];
let element = vec.get(2);  // Some(3)
let out_of_bounds = vec.get(10);  // None
```

#### String Operations
```rust
let text = "hello world";
let first_char = text.chars().next();  // Some('h')
let found = text.find("world");       // Some(6)
let not_found = text.find("mars");   // None
```

#### Configuration Values
```rust
let config = HashMap::from([
    ("timeout", Some(30)),
    ("retries", None),
]);

let timeout = config.get("timeout").flatten();  // Some(30)
let retries = config.get("retries").flatten();  // None
```

> **Option makes absence explicit and eliminates null pointer exceptions!**

---

## Sample Code - Error Handling Examples

### 🎪 Live Coding Examples

#### Example 1: Option for Safe Operations

```rust
fn main() {
    let numbers = vec![10, 20, 30];
    
    // Safe access with Option
    let first = get_element(&numbers, 0);
    let missing = get_element(&numbers, 10);
    
    match first {
        Some(value) => println!("First: {}", value),
        None => println!("No element found"),
    }
    
    match missing {
        Some(value) => println!("Found: {}", value),
        None => println!("Index out of bounds"),
    }
    
    // Chaining Option operations
    let doubled = get_element(&numbers, 1)
        .map(|n| n * 2)
        .filter(|&n| n > 25)
        .unwrap_or(0);
    println!("Danged and filtered: {}", doubled);
}

fn get_element(vec: &Vec<i32>, index: usize) -> Option<i32> {
    if index < vec.len() {
        Some(vec[index])
    } else {
        None
    }
}
```

#### Example 2: Custom Error Types

```rust
use std::fmt;

#[derive(Debug)]
enum AppError {
    InvalidInput(String),
    NetworkError(String),
    ParseError(String, String),  // field, value
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            AppError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            AppError::ParseError(field, value) => {
                write!(f, "Parse error in '{}': '{}'", field, value)
            }
        }
    }
}

fn validate_email(email: &str) -> Result<(), AppError> {
    if email.is_empty() {
        return Err(AppError::InvalidInput("Email cannot be empty".to_string()));
    }
    
    if !email.contains('@') {
        return Err(AppError::InvalidInput("Email must contain @".to_string()));
    }
    
    if email.len() > 255 {
        return Err(AppError::InvalidInput("Email too long".to_string()));
    }
    
    Ok(())
}

fn parse_port(input: &str) -> Result<u16, AppError> {
    input.parse::<u16>()
        .map_err(|_| AppError::ParseError("port".to_string(), input.to_string()))
        .and_then(|port| {
            if port == 0 {
                Err(AppError::InvalidInput("Port cannot be 0".to_string()))
            } else if port > 65535 {
                Err(AppError::InvalidInput("Port too large".to_string()))
            } else {
                Ok(port)
            }
        })
}

fn main() {
    match validate_email("user@example.com") {
        Ok(_) => println!("Email is valid"),
        Err(e) => println!("Email error: {}", e),
    }
    
    match parse_port("8080") {
        Ok(port) => println!("Valid port: {}", port),
        Err(e) => println!("Port error: {}", e),
    }
}
```

#### Example 3: Error Propagation with ?

```rust
use std::fs;
use std::io;
use std::path::Path;

fn read_user_data() -> Result<String, io::Error> {
    let username = get_username()?;      // Propagate if Err
    let user_file = format!("{}.json", username);
    let content = fs::read_to_string(&user_file)?;  // Propagate if Err
    Ok(content)
}

fn get_username() -> Result<String, io::Error> {
    // Simulate reading username from environment
    match std::env::var("USER") {
        Ok(name) => Ok(name),
        Err(_) => Err(io::Error::new(io::ErrorKind::NotFound, "No USER env var")),
    }
}

fn process_user_file() -> Result<(), Box<dyn std::error::Error>> {
    let data = read_user_data()?;
    println!("User data: {}", data);
    Ok(())
}

fn main() {
    match process_user_file() {
        Ok(_) => println!("Processing completed successfully"),
        Err(e) => println!("Processing failed: {}", e),
    }
}
```

### 🔍 Error Handling Best Practices

```rust
// ✅ Good: Specific error types
fn parse_age(input: &str) -> Result<u8, ParseAgeError> {
    // Specific validation with clear error information
}

// ❌ Avoid: Generic error types
fn parse_age(input: &str) -> Result<u8, String> {
    // Loses type safety and context
}

// ✅ Good: Early validation
fn validate_user(user: User) -> Result<User, ValidationError> {
    if user.name.is_empty() {
        return Err(ValidationError::EmptyName);
    }
    // Continue validation...
    Ok(user)
}

// ❌ Avoid: Panic for recoverable errors
fn parse_config() -> Config {
    // Don't use panic! for expected failures
}
```

**Error handling in Rust makes your programs robust and your failures explicit!**

---

## Exercise 1 - Option Handling

### 🎯 Exercise: Safe Operations with Option

#### 📝 Problem Statement

Implement a **safe calculator** that handles edge cases using Option:

```rust
fn main() {
    let numbers = vec![10, 20, 30, 40, 50];
    
    // TODO: Implement safe operations
    println!("First element: {:?}", safe_first(&numbers));
    println!("Last element: {:?}", safe_last(&numbers));
    println!("Middle element: {:?}", safe_middle(&numbers));
    
    let empty_vec: Vec<i32> = vec![];
    println!("Empty first: {:?}", safe_first(&empty_vec));
    
    // TODO: Test safe math operations
    let result1 = safe_divide(20, 4);
    let result2 = safe_divide(20, 0);
    println!("20 / 4 = {:?}", result1);
    println!("20 / 0 = {:?}", result2);
    
    // TODO: Chain operations
    let chained = safe_first(&numbers)
        .and_then(|&n| safe_divide(100, n))
        .and_then(|result| if result > 10 { Some(result) } else { None });
    println!("Chained result: {:?}", chained);
}

// TODO: Implement this function
fn safe_first<T>(vec: &Vec<T>) -> Option<&T> {
    // Return first element safely
    None // Placeholder
}

// TODO: Implement this function
fn safe_last<T>(vec: &Vec<T>) -> Option<&T> {
    // Return last element safely
    None // Placeholder
}

// TODO: Implement this function
fn safe_middle<T>(vec: &Vec<T>) -> Option<&T> {
    // Return middle element safely
    // For even length, return the element just left of center
    None // Placeholder
}

// TODO: Implement this function
fn safe_divide(numerator: i32, denominator: i32) -> Option<i32> {
    // Safe division that returns None for division by zero
    None // Placeholder
}

// TODO: Bonus: Implement this function
fn safe_nth_power(vec: &Vec<i32>, n: usize, power: u32) -> Option<i32> {
    // Return vec[n]^pow(power) if both operations succeed
    // Handle out-of-bounds and overflow
    None // Placeholder
}
```

#### 🎯 Learning Objectives

✅ Practice **Option creation** from safe operations
✅ Use **Option methods** like `and_then`, `map`, `filter`
✅ Chain **multiple operations** safely
✅ Handle **edge cases** gracefully

#### 💡 Hints

- Use `vec.first()`, `vec.last()` for built-in Option returns
- For middle element, use `len()` and integer division
- Division by zero is the main concern in `safe_divide`
- Use `checked_pow()` for safe exponentiation
- `and_then()` is perfect for chaining operations that may fail

#### 🚀 Challenge Requirements

1. All functions should **handle edge cases** safely
2. Use **Option methods** instead of explicit matching where appropriate
3. Chained operations should **stop early** on None
4. Bonus function should handle **both bounds checking** and overflow

> **Think about all the ways operations can fail and handle them gracefully!**

---

##  Exercise 1 Solution

### ✅ Solution: Safe Option Operations

#### 🔧 Complete Implementation

```rust
fn main() {
    let numbers = vec![10, 20, 30, 40, 50];
    
    println!("First element: {:?}", safe_first(&numbers));
    println!("Last element: {:?}", safe_last(&numbers));
    println!("Middle element: {:?}", safe_middle(&numbers));
    
    let empty_vec: Vec<i32> = vec![];
    println!("Empty first: {:?}", safe_first(&empty_vec));
    
    let result1 = safe_divide(20, 4);
    let result2 = safe_divide(20, 0);
    println!("20 / 4 = {:?}", result1);
    println!("20 / 0 = {:?}", result2);
    
    let chained = safe_first(&numbers)
        .and_then(|&n| safe_divide(100, n))
        .and_then(|result| if result > 10 { Some(result) } else { None });
    println!("Chained result: {:?}", chained);
}

fn safe_first<T>(vec: &Vec<T>) -> Option<&T> {
    vec.first().copied()
}

fn safe_last<T>(vec: &Vec<T>) -> Option<&T> {
    vec.last()
}

fn safe_middle<T>(vec: &Vec<T>) -> Option<&T> {
    if vec.is_empty() {
        return None;
    }
    let mid_index = (vec.len() - 1) / 2;
    vec.get(mid_index)
}

fn safe_divide(numerator: i32, denominator: i32) -> Option<i32> {
    if denominator == 0 {
        None
    } else {
        Some(numerator / denominator)
    }
}

fn safe_nth_power(vec: &Vec<i32>, n: usize, power: u32) -> Option<i32> {
    vec.get(n)
        .and_then(|&base| base.checked_pow(power))
}
```

#### 🧠 Key Concepts Explained

1. **Built-in Option Methods**:
   ```rust
   vec.first().copied()  // Returns Option<&T>, copies the value
   ```
   - `first()`, `last()` already return `Option`
   - `copied()` converts `Option<&T>` to `Option<T>` for `Copy` types

2. **Safe Indexing**:
   ```rust
   vec.get(mid_index)  // Returns Option instead of panicking
   ```
   - Avoids **out-of-bounds panic**
   - **Graceful handling** of missing elements

3. **Conditional Operations**:
   ```rust
   if denominator == 0 { None } else { Some(numerator / denominator) }
   ```
   - Explicit **failure conditions**
   - Returns `None` for **invalid operations**

4. **Chaining with and_then**:
   ```rust
   .and_then(|&base| base.checked_pow(power))
   ```
   - **Stops on first None**
   - Each operation can fail independently
   - `checked_pow()` handles overflow

#### 💡 Why This Solution Works

```mermaid
graph LR
    A[Input] --> B[Safe Operation]
    B --> C{Success?}
    C -->|Yes| D[Some T>]
    C -->|No| E[None]
    
    D --> F[Continue chain]
    E --> G[Stop chain]
    
    F --> H[Next operation]
    G --> I[Handle None case]
    
    style D fill:#90EE90
    style E fill:#FFB6C1
```

- **Zero-cost abstractions**: No runtime overhead for success cases
- **Early termination**: Chain stops on first failure
- **Explicit failure**: All failure modes are clearly defined
- **Type safety**: Compile-time guarantees about Option handling

#### 🚀 Option Best Practices

| Pattern | Use Case | Example |
|---------|-----------|---------|
| **Safe Access** | Vector/string access | `vec.get(index)` |
| **Chain Operations** | Multiple fallible steps | `opt.and_then(...)` |
| **Default Values** | Provide fallback | `opt.unwrap_or(default)` |
| **Conditional** | Filter Some values | `opt.filter(|x| condition)` |
| **Transformation** | Modify contained value | `opt.map(|x| transformation)` |

---

#### 🧠 Advanced Error Concepts

1. **Rich Error Information**:
   ```rust
   ValidationError::TooShort(String, usize, usize)  // field, required, actual
   ```
   - **Contextual data** in error variants
   - **Helps debugging** with specific details
   - **User-friendly** error messages

2. **Display Implementation**:
   ```rust
   impl std::fmt::Display for ValidationError {
       fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
           match self { /* detailed messages */ }
       }
   }
   ```
   - **Custom formatting** for error output
   - **Structured messages** vs. simple strings
   - **Internationalization-friendly** error handling

3. **Error Propagation with ?**:
   ```rust
   let valid_username = validate_username(username)?;
   let valid_email = validate_email(email)?;
   let valid_age = validate_age(age)?;
   ```
   - **Early termination** on validation failure
   - **Clean code** without nested matches
   - **Preserves error context**

4. **Comprehensive Validation**:
   ```rust
   if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
       return Err(ValidationError::InvalidFormat(/*...*/));
   }
   ```
   - **Character-level validation**
   - **Complex rule checking**
   - **Detailed error reporting**

### 🚀 Proposed Exercises

#### A: File Processing with Errors

```rust
#[derive(Debug)]
enum ProcessingError {
    FileNotFound(String),
    InvalidFormat(String, String),
    DataCorruption(String),
}

fn process_config_file(path: &str) -> Result<Config, ProcessingError> {
    // Read and parse config file with comprehensive error handling
}
```

#### B: Network Request Handler

```rust
#[derive(Debug)]
enum NetworkError {
    Timeout,
    ConnectionFailed(String),
    InvalidResponse(u16, String),
    RateLimited { retry_after: u32 },
}

type NetworkResult<T> = Result<T, NetworkError>;

fn fetch_data(url: &str) -> NetworkResult<String> {
    // Simulate HTTP request with error handling
}
```

> **🎓 Next Topic**: Structs - Custom Data Structures

---

## 🎓 Summary: Error Handling Mastery

✅ **Option<T>**: Handle absence of values safely
✅ **Result<T, E>**: Handle recoverable errors explicitly
✅ **Custom Error Types**: Rich context with structured information
✅ **Error Propagation**: Clean error handling with `?` operator
✅ **Composable Operations**: Chain fallible operations safely

**Rust error handling makes your failures explicit and your programs robust!** 🦀