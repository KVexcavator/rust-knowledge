/*
В Rust вызывающему коду не нужно знать, является ли сообщение строковым литералом или динамически сформированной строкой; при этом не требуется явного вызова функции освобождения памяти. 
Cow - это перечисление(enum) с двумя вариантами: Borrowed (заимствованное) и Owned (владеемое). 
Когда значение выходит из области видимости, оно автоматически уничтожается (drop): в случае с Borrowed (литералом) ничего делать не нужно, а в случае с Owned — освобождается сама строка.
В примере match для того, чтобы показать, какой именно вариант был получен.
*/

use std::borrow::Cow;

type Reason = Cow<'static, str>;

fn is_divisible(n: i32, d: i32) -> Result<(), Reason> {
    if d == 0 {
        return Err("division by zero".into());
    }
    if n % d != 0 {
        return Err(format!("{n} is not divisible by {d}").into())
    }
    Ok(())
}


fn main() {
    let n = 100;
    for i in 0..=3 {
        match is_divisible(n, i) {
            Err(Cow::Borrowed(s)) => println!("Borrowed:{s}"),
            Err(Cow::Owned(s))    => println!("Owned: {s}"),
            Ok(()) => println!("{n} divisible by {i}"),
        }
    }
}

/*
Вывод:
Borrowed:division by zero
100 divisible by 1
100 divisible by 2
Owned: 100 is not divisible by 3
*/

/*
Метод into() преобразует значение в тип, который должна вернуть функция — в данном случае Cow.
При вызове "division by zero".into() мы получаем Cow::Borrowed: поскольку это строковый литерал, копирования данных не происходит. 
В случае с format!(…).into() мы получаем Cow::Owned: макрос format! создает новую строку (`String`), которой и владеет Cow.
В контексте Cow<'static, str> это означает, что заимствованные данные остаются валидными на протяжении всего времени работы программы.
 */