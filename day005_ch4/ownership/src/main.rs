fn main() {
    println!("Hello, world!");

// This kind of string can be mutated:
    let mut s = String::from("hello");

    s.push_str(", world!"); // push_str() appends a literal to a String

    println!("{s}"); // this will print `hello, world!`
}


//references and borrowing
fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1); // we pass a reference to s1
    println!("Length of the '{s1}' is {len}");
}
fn calculate_length(s: &String) -> usize { // s is a reference to a String
    s.len()
}

//throws error
As always, we can use curly brackets to create a new scope, allowing for multiple mutable references, just not simultaneous ones:

    let mut s = String::from("hello");

    {
        let r1 = &mut s;
    } // r1 goes out of scope here, so we can make a new reference with no problems.

    let r2 = &mut s;
Rust enforces a similar rule for combining mutable and immutable references. This code results in an error:

This code does not compile!
    let mut s = String::from("hello");

    let r1 = &s; // no problem
    let r2 = &s; // no problem
    let r3 = &mut s; // BIG PROBLEM

    println!("{r1}, {r2}, and {r3}");



