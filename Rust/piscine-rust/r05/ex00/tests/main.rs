use r05_ex00::{Animal, Cat, Dog, Parrot};

#[test]
fn speak() {
    assert_eq!(Dog.speak(), "Dog says Woof");
    assert_eq!(Cat.speak(), "Cat says Meow");
    let p = Parrot {
        phrase: "hello".to_string(),
    };
    assert_eq!(p.speak(), "Parrot says hello");
}

#[test]
fn dynamic_dispatch() {
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
    let all: Vec<String> = zoo.iter().map(|a| a.speak()).collect();
    assert_eq!(all.join(", "), "Dog says Woof, Cat says Meow");
}
