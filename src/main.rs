//1. Простой макрос для логирования

// Объявление макроса через macro_rules!
macro_rules! log_info {
    ($msg:expr) => { // $msg - переменная выражения (expression)
        println!("[INFO] {}", $msg);
    };
}

fn main() {
    log_info!("Программа запущена"); // [INFO] Программа запущена
}
//Объяснение:

//macro_rules! - ключевое слово для создания макросов

//($msg:expr) - захват выражения (expression) в переменную $msg

//expr - один из типов фрагментов (fragment specifiers), другие примеры: ident, block, stmt и т.д.
