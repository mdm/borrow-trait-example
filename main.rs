mod after;
mod before;

use before::Element;

fn main() {
    let mut element = Element::new("foo", Some("bar"));
    element.set_attribute("baz", Some("qux"), "quux".to_string());

    for _ in 0..100_000_000 {
        let _ = std::hint::black_box(element.attribute("baz", Some("qux")));
    }
}
