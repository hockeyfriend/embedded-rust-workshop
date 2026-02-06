fn main() {
    println!("Enums Exercise");

    // TODO: Create instances of different enum variants
    let status = Status::InProgress;
    let ip_address = IpAddress::V4(String::from("192.168.1.1"));
    let message = Message::ChangeColor(255, 0, 0);

    // TODO: Use pattern matching to handle each enum variant
    print_status(&status);
    print_ip_address(&ip_address);
    process_message(&message);

    // TODO: Create methods on enums
    println!("Status string: {}", status.as_string());

    // TODO: Use Option enum
    let maybe_number = Some(42);
    let no_number: Option<i32> = None;

    // TODO: Practice Option handling
    print_number(maybe_number);
    print_number(no_number);

    // Challenge: Create and use Result enum
    let result = divide(10, 2);
    print_division_result(result);

    let error_result = divide(10, 0);
    print_division_result(error_result);
}

// TODO: Define Status enum with variants: Pending, InProgress, Completed, Failed(String)
#[derive(Debug)]
enum Status {
    //...
}

// TODO: Implement method for Status enum
impl Status {
    fn as_string(&self) -> &'static str {
        match self {
            (_) => "",
        }
    }
}

// TODO: Define IpAddress enum
#[derive(Debug)]
enum IpAddress {
    //
}

// TODO: Define Message enum with variants:
// - Quit
// - Write(string)
// - Move { i32, i32 }
// - ChangeColor(i32, i32, i32)
#[derive(Debug)]
enum Message {
    //...
}

// TODO: Implement print_status function
fn print_status(status: &Status) {
    println!("Status: {:?}", status);
}

// TODO: Implement print_ip_address function
fn print_ip_address(ip: &IpAddress) {
    println!("IP Address: {:?}", ip);
}

// TODO: Implement process_message function
fn process_message(message: &Message) {
    println!("Message: {:?}", message);
}

// TODO: Implement print_number function
fn print_number(number: Option<i32>) {
    //
}

// TODO: Implement divide function that returns Result
fn divide(a: i32, b: i32) -> Result<i32, String> {
    //
}

// TODO: Implement print_division_result function
fn print_division_result(result: Result<i32, String>) {
    //
}
