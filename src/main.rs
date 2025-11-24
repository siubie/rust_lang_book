fn main() {
    let width = 10;
    let height = 5;

    println!(
        "The area of the rectangle is {} square units.",
        area(width, height)
    );
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}
