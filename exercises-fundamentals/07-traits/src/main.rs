fn main() {
    println!("Traits Exercise");

    // TODO: Create different types and use common trait
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from(
            "The Pittsburgh Penguins once again are the best hockey team in the NHL.",
        ),
    };

    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };

    // TODO: Use the Summary trait
    println!("New article available! {}", article.summarize());
    println!("New tweet! {}", tweet.summarize());

    // TODO: Use default implementation
    println!("Article default summary: {}", article.default_summarize());

    // TODO: Use trait as parameters
    notify(&article);
    notify(&tweet);

    // TODO: Use trait bounds
    let largest = largest_i32(&vec![34, 50, 25, 100, 65]);
    println!("The largest i32 is {}", largest);

    let largest_char = largest_char(&vec!['y', 'm', 'a', 'q']);
    println!("The largest char is {}", largest_char);

    // TODO: Use blanket implementations
    let point1 = Point { x: 1, y: 2 };
    let point2 = Point { x: 3, y: 4 };
    println!("Point1 + Point2 = {:?}", point1 + point2);

    // Challenge: Implement multiple traits
    let mut post = BlogPost {
        title: String::from("Rust Traits"),
        content: String::from("Traits are awesome!"),
        author: String::from("Rustacean"),
        views: 100,
    };

    println!("Post summary: {}", post.summarize());
    post.increment_views();
    println!("Post after increment: {:?}", post);
}

// TODO: Define Summary trait
trait Summary {
    fn summarize(&self) -> String;

    // Default implementation
    fn default_summarize(&self) -> String {
        String::from("(Read more...)")
    }
}

// TODO: Define NewsArticle struct
#[derive(Debug)]
struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

// TODO: Implement Summary for NewsArticle
impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

// TODO: Define Tweet struct
#[derive(Debug)]
struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

// TODO: Implement Summary for Tweet
impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

// TODO: Define function that takes trait as parameter
fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// TODO: Alternative syntax using trait bounds
fn notify_bound<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// TODO: Define function with trait bounds for generics
fn largest_i32(list: &[i32]) -> &i32 {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// TODO: Define Point struct and implement Add trait
#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl std::ops::Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// TODO: Define BlogPost struct and implement multiple traits
#[derive(Debug)]
struct BlogPost {
    title: String,
    content: String,
    author: String,
    views: u32,
}

impl Summary for BlogPost {
    fn summarize(&self) -> String {
        format!("{} by {} ({} views)", self.title, self.author, self.views)
    }
}

// Define a custom trait for view counting
trait ViewCounter {
    fn increment_views(&mut self);
    fn get_views(&self) -> u32;
}

impl ViewCounter for BlogPost {
    fn increment_views(&mut self) {
        self.views += 1;
    }

    fn get_views(&self) -> u32 {
        self.views
    }
}

// TODO: Define a trait that can be implemented for any type
trait Printable {
    fn print(&self);
}

// Blanket implementation for any type that implements Display
impl<T: std::fmt::Display> Printable for T {
    fn print(&self) {
        println!("{}", self);
    }
}
