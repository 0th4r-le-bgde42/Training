pub fn triangle(h: usize) -> String {
    if h == 0 {
        "".to_string();
    }

    let stars = String::from("*");
    let mut tri = String::from("");
    for i in 0..h {
        for _ in 0..i + 1 {
            String::push_str(&mut tri, &stars);
        }
        String::push_str(&mut tri, "\n");
    }
    tri
}
