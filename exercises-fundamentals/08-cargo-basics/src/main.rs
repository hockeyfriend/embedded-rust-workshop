fn main() {
    println!("Cargo Basics Exercise");

    // TODO: Explore workspace structure
    println!("Current exercise demonstrates Cargo basics");

    // TODO: Use workspace dependencies
    let data = serde_json::json!({
        "message": "Hello from workspace!",
        "numbers": [1, 2, 3, 4, 5]
    });

    println!(
        "JSON data: {}",
        serde_json::to_string_pretty(&data).unwrap()
    );

    // TODO: Practice building different profiles
    println!("Debug profile information");

    // TODO: Use features (if defined)
    // println!("Using features if available");

    // TODO: Work with different target configurations
    println!("Current configuration info");

    // Challenge: Create and use a binary and a library in the same package
    println!("Demonstrating binary + library structure");

    // Test workspace functionality
    if cfg!(debug_assertions) {
        println!("Running in debug mode");
    } else {
        println!("Running in release mode");
    }
}

// TODO: Create a library module
pub mod calculator {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn multiply(a: i32, b: i32) -> i32 {
        a * b
    }

    // Function that demonstrates conditional compilation
    pub fn special_feature() -> String {
        #[cfg(feature = "special")]
        return "Special feature enabled!".to_string();

        #[cfg(not(feature = "special"))]
        return "Standard feature".to_string();
    }
}

// TODO: Create a utility module
pub mod utils {
    use std::env;

    pub fn print_env_info() {
        println!("Current directory: {:?}", env::current_dir());
        println!("Cargo manifest dir: {:?}", env::var("CARGO_MANIFEST_DIR"));
    }

    pub fn get_build_info() -> String {
        format!(
            "Built on {} at {}",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        )
    }
}

// TODO: Demonstrate different build configurations
#[cfg(debug_assertions)]
fn debug_only_function() {
    println!("This function only exists in debug builds");
}

#[cfg(not(debug_assertions))]
fn release_only_function() {
    println!("This function only exists in release builds");
}

// TODO: Create struct that uses serde for serialization/deserialization
#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Config {
    name: String,
    version: String,
    debug: bool,
}

impl Config {
    fn new(name: String, version: String, debug: bool) -> Self {
        Config {
            name,
            version,
            debug,
        }
    }

    fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    fn from_json(json_str: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json_str)
    }
}
