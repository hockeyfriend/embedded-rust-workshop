fn main() {
    println!("Pattern Matching Exercise");
    
    let number = 15;
    
    // TODO: Use pattern matching to categorize numbers
    match number {
        // Add patterns for:
        // 0 -> "Zero"
        // 1-9 -> "Single digit"
        // 10-99 -> "Two digits"
        // 100+ -> "Many digits"
        _ => "Other",
    };
    
    let point = Point { x: 3, y: 4 };
    
    // TODO: Destructure the Point struct
    match point {
        // Add pattern to match Point and extract x, y
    };
    
    let message = Message::Write(String::from("Hello"));
    
    // TODO: Match on different enum variants
    match message {
        // Add patterns for all Message variants
    };
    
}

// TODO: Define Point struct
struct Point {
    x: i32,
    y: i32,
}

// TODO: Define Message enum with variants:
// - Quit
// - Write(string)
// - Move { i32, i32 }
// - ChangeColor(i32, i32, i32)
enum Message {
    ...
}

// TODO: Implement function that uses pattern matching
fn process_coordinates(coord: (i32, i32)) -> String {
    match coord {
        _ => "",
    }
}
