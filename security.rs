fn main() {
    // Variables are immutable by default
    let language = "Rust";
    
    // Use 'mut' to make a variable changeable
    let mut version = 1;
    version += 1;

    // println! is a macro (indicated by the '!') that prints to the console
    println!("Hello, {}! Version: {}", language, version);
}
