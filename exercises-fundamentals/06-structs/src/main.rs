fn main() {
    println!("Structs Exercise");

    // TODO: Create and use basic struct
    let user = User {
        id: 1,
        username: String::from("alice"),
        email: String::from("alice@example.com"),
        active: true,
    };

    println!("User: {}", user);
    println!("User details: {:?}", user);

    // TODO: Create tuple struct
    let color = Color(255, 0, 0);
    println!("Color RGB: {} {} {}", color.0, color.1, color.2);

    // TODO: Create unit struct
    let always_true = AlwaysTrue;
    println!("Always true: {}", always_true.is_true());

    // TODO: Update struct fields
    let mut user2 = user.clone();
    user2.active = false;
    println!("Updated user: {}", user2);

    // TODO: Use struct update syntax
    let user3 = User {
        username: String::from("bob"),
        email: String::from("bob@example.com"),
        ..user2
    };
    println!("User3: {}", user3);

    // TODO: Implement methods on structs
    println!("User email domain: {}", user.get_email_domain());

    // Challenge: Create a struct with lifetimes
    let text = String::from("Hello, world!");
    let important_part = ImportantPart {
        part: &text[0..5],
        description: "Greeting",
    };
    println!("Important part: {}", important_part.summarize());
}

// TODO: Define User struct with fields: id (u64), username (String), email (String), active (bool)
#[derive(Debug, Clone)]
struct User {
    id: u64,
    username: String,
    email: String,
    active: bool,
}

// TODO: Implement Display trait for User
impl std::fmt::Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.username, self.email)
    }
}

// TODO: Implement methods for User
impl User {
    // Method to get email domain
    fn get_email_domain(&self) -> &str {
        // Extract domain from email
        if let Some(at_pos) = self.email.find('@') {
            &self.email[at_pos + 1..]
        } else {
            "unknown"
        }
    }

    // Method to deactivate user
    fn deactivate(&mut self) {
        self.active = false;
    }

    // Associated function (static method) to create new user
    fn new(id: u64, username: String, email: String) -> Self {
        User {
            id,
            username,
            email,
            active: true,
        }
    }
}

// TODO: Define tuple struct Color
#[derive(Debug)]
struct Color(i32, i32, i32);

// TODO: Define unit struct AlwaysTrue
#[derive(Debug)]
struct AlwaysTrue;

impl AlwaysTrue {
    fn is_true(&self) -> bool {
        true
    }
}

// TODO: Define struct with lifetimes
struct ImportantPart<'a> {
    part: &'a str,
    description: &'a str,
}

impl<'a> ImportantPart<'a> {
    fn summarize(&self) -> String {
        format!("{}: {}", self.description, self.part)
    }
}
