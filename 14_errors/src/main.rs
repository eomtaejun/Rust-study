// 기본 라이브러리에 포함
// enum Result<T, E>{
//     Ok(T),
//     Err(E),
// }

use std::fs::{self, File};
use std::io::{ErrorKind, Error, Read};

fn main() {
    /*
        Error의 종류
        1. recoverable (복구 가능)
            - File not found -> 다른  경로를 입력받아서 재시도
            - Result<T, E> 로 처리
        2. unrecoverable (복구 불능)
            - 배열의 범위 밖 접근
            - panic! 으로 처리
            - 복구 가능한 경우에도 프로세스를 종료시켜야할 경우에 의도적으로 panic!을 사용하기도 함
     */

    // 의도적 강제 종료
    // panic!("force quit");

    // 복구 불능
    // let v=vec![1, 2, 3];
    // v[99];

    let file=File::open("test.txt");

    let file=match file{
        Ok(f)=>Ok(f),
        Err(e)=>match e.kind(){
            ErrorKind::NotFound=>File::create("test.txt"), 
            _=>panic!("파일 접근 실패")
        }
    };
    // open()은 성공 시 Ok(File), 실패 시 Err(error)인 Result를 반환
    // let file: File=File::open("test.txt").unwrap();                   // open()을 성공하면 File 자체를 꺼내고, 실패하면 panic!으로 중단
    // let file: File=File::open("test.txt").expect("파일을 열 수 없음");  // unwrap()과 같지만 오류 메시지를 지정 가능


    // error 전파
    let username=read_username();
    println!("username: {:?}", username);
}

// 오류 전파하기: 발생했을 때 에러를 뱉는 것이 아닌 호출한 위치에 에러를 반환
fn read_username()->Result<String, Error>{
    let mut file=File::open("test.txt")?;   // 마지막 ?는 아래 코드의 축약 표현
    // let mut file=match file_result{
    //     Ok(file)=>file,
    //     Err(e)=>return Err(e)
    // };

    let mut username=String::new();

    file.read_to_string(&mut username)?;    // 아래 코드의 축약 표현
    Ok(username)
    // match file.read_to_string(&mut username){
    //     Ok(_)=>Ok(username),
    //     Err(e)=>Err(e)
    // }

    // 아래와 같이 체이닝을 통해 축약 가능
    // File::open("test.txt")?.read_to_string(&mut username)?;

    // fs에서 위 기능 자동 제공 (축약 표현)
    // fs::read_to_string("test.txt")
}