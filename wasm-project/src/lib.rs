mod utils;

use wasm_bindgen::prelude::*;

#[wasm_bindgen] // rust와 wasm이 소통하기 위한 요소라는 의미의 directive
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen] // rust와 wasm이 소통하기 위한 요소라는 의미의 directive
pub fn greet(string: &str) {
    alert(&format!("Hello, {}!", string));
}
