use std::io::{self, BufRead};
fn main() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = axiom::App::open(dir.path(), false).unwrap();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let result = match serde_json::from_str(&line) {
            Ok(r) => app.run(r),
            Err(_) => continue,
        };
        println!("{}", serde_json::to_string(&result).unwrap());
    }
}
