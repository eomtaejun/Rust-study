// fn smallest_i32(list: &[i32])->&i32{
//     let mut smallest=&list[0];

//     for item in list{
//         if (item<smallest){
//             smallest=item;
//         }
//     }

//     smallest
// }
// fn smallest_char(list: &[char])->&char{
//     let mut smallest=&list[0];

//     for item in list{
//         if (item<smallest){
//             smallest=item;
//         }
//     }

//     smallest
// }

// generics function
fn smallest<T: std::cmp::PartialOrd>(list: &[T])->&T{
    let mut smallest=&list[0];

    for item in list{
        if item<smallest{
            smallest=item;
        }
    }

    smallest
}

// struct + generics
#[derive(Debug)]
struct Point<T>{
    x: T,
    y: T
}

// method + generics
impl<T> Point<T>{
    fn x(&self)->&T{
        &self.x
    }
}

fn main() {
    /*
        Generics: 여러 타입에 대해 공통 코드를 작성

        1. generics function
        2. struct + generics
        3. enum + generics: enum Option<T> / enum Result<T, E> 모두 generics의 성격을 가지고 있음
        4. method + generics
     */

    let numbers=vec![3, 4, 1, 6, 8, 10];
    let result=smallest(&numbers);
    println!("가장 작은 수: {}", result);

    let chars=vec!['문', '자', '열'];
    let result=smallest(&chars);
    println!("가장 작은 문자: {}", result);

    let result=smallest(&["홍길동", "둘리", "도우너"]);
    println!("가장 작은 문자열: {}", result);


    // struct + generics
    let p1=Point{x: 2, y: 3};
    let p2=Point{x: 5.0, y: 1.0};
    println!("p1: {:?} / p2: {:?}", p1, p2);

    // method + generics
    println!("p1.x(): {}", p1.x());
}
