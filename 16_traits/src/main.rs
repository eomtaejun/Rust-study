trait Greet{
    fn greeting(&self)->String;
}

#[derive(Debug)]
enum Pet{
    Dog,
    Cat,
    Tiger
}
impl Greet for Pet{
    fn greeting(&self)->String{
        match self{
            Pet::Dog=>String::from("멍멍"),
            Pet::Cat=>String::from("야옹"),
            Pet::Tiger=>String::from("어흥"),
        }
    }
}

struct Person{
    name: String,
    active: bool
}
impl Greet for Person{
    fn greeting(&self)->String{
        String::from("반갑습니다")
    }
}

use std::fmt::{Debug, Display};

// parameter로 trait 전달
// fn meet<T: Greet+Debug, U: Greet+Display>(one: &T, another: &U){
fn meet<T, U>(one: &T, another: &U)
where
    T: Greet+Debug,
    U: Greet+Display
{
    println!("첫 번째가 인사합니다: {}", one.greeting());
    println!("두 번째가 인사합니다: {}", another.greeting());
}

impl Display for Person{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name.as_str())
    }
}

fn main() {
    /*
        Traits: 다양한 타입 중에 제약 조건을 만족하는 타입으로 한정
     */

    let cat=Pet::Cat;
    let user=Person{
        name: String::from("user"),
        active: true
    };
    meet(&cat, &user);
}
