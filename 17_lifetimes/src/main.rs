fn short_lifetime(){
    let x;

    // y를 참조하고 있지만 스코프를 벗어나는 순간 y가 사라져 print를 하지 못함
    {
        let y=5;
        x=&y;   // borrowed value does not live long enough
    }

    println!("x: {}", x);
}
fn ok_lifetime(){
    let y=5;

    let x=&y;

    println!("x: {}", x);
}

fn main() {
    /*
        참조의 수명 Lifetimes
        - Rust 고유 시스템
        - Generics: 어떤 타입의 특성을 제한
        - 수명: 참조값이 필요한 만큼 유효하게 선언
        - 모든 참조값에는 유효 수명이 있다.
        - 타입 추론으로 타입 선언을 생략할 수 있듯, 대부분 생략 가능

        임대 검사 The Borrow Checker
        - Type Check처럼 임대한 참조의 수명이 유효한지 검사하는 임대검사
        - 참조의 수명 <= 원래 값의 수명

        수명 표기 생략 규칙 Lifetime Elision Rules
        1. 각각의 파라미터에 차례로 수명 표기
        2. 파라미터가 하나라면, 모든 반환값에 해당 수명 부여 (대부분 이 경우)
        3. 메서드고, 여러 파라미터 중 하나가 &self 또는 &mut self라면, 모든 반환값 수명에 self 수명을 반영 (구조체의 수명 == 반환값의 수명)
     */


    // 반환값 수명
    let s1=String::from("test");
    let result;
    {
        let s2=String::from("test string");
        result=longest(s1.as_str(), s2.as_str());   // (스코프 밖의 println을 실행할 시) 임대한 수명이 더 짧음
        // println!("{} is longer", result);
    }
    println!("{} is longer", result);
}

// 임대 수명 명시
fn longest<'a>(s1: &'a str, s2: &'a str)->&'a str{
    if s1.len()>s2.len(){
        s1
    } else{
        s2
    }
}


// 구조체 임대 수명 표기 (문자열을 참조하여 사용하기 때문에 언제까지 안전하게 사용할 수 있는지 표시)
struct ImportantPart<'a>{
    part: &'a str
}
fn lifetime_in_struct(){
    let sentences=String::from("안녕하세요. Rust의 참조 수명에 대해 알아볼게요.");
    let first_sentence=sentences.split('.').next().expect("마침표 '.'를 찾을 수 없어요");
    let i=ImportantPart{part: first_sentence};
}

// static 수명
fn static_lifetime(){
    let s: &'static str="프로그램 실행 중 내내 유효한 수명";
}


/*
    수명 표기 생략 사례
*/

// 2. 파라미터가 하나라면, 모든 반환값에 해당 수명 부여 (대부분 이 경우)
fn first_word(s: &str)->&str{   // fn first_word<'a>(s: &'a str)->&'a str{
    s
}

// 3. 메서드고, 여러 파라미터 중 하나가 &self 또는 &mut self라면, 모든 반환값 수명에 self 수명을 반영 (구조체의 수명 == 반환값의 수명)
impl<'a> ImportantPart<'a>{
    fn notice(&self, text: &str)->&str{    // fn notice<'b>(&'a self, text: &'b str)->&'a str{
        println!("공지사항: {}", text);
        self.part
    }
}