// Попытка использовать трейты для представления модели наследования, как в ООП

// Калькуляторы принимают операнды, такие как числа и выражения, и выполняют над ними операции, такие как сложение и вычитание
// Операторы могут быть унарными операторами, такими как отрицание или квадратный корень, 
// или бинарными операторами, такими как сложение и вычитание. 
// Операторы имеют приоритет, поэтому умножение происходит перед сложением. 
// Операнды хранятся в стеке, потому что не известно, сколько их есть. 
// Операторы должны иметь какое-то действие «применить», которое выполняет операцию над операндами.

// Абстрактный класс Operator, который имеет два абстрактных подкласса, UnaryOperator и BinaryOperator,

use core::error;
use std::io::Write;
use std::process::exit;
use std::result;


trait Operand {
    fn evaluate(&self) -> f64;
}

trait  Operator {
    // приоритет
    fn precedence(&self) -> u8;
    fn symbol(&self) -> char;
    fn push_operand(&mut self, operand: Box<dyn Operand>);
    fn pop_operand(&mut self) -> Box<dyn Operand>;
    fn apply(&mut self) -> Box<dyn Operand>;
}

fn evaluate_expression(expression: &str) -> Result<String, String> {
    todo!()
}

fn main(){
    let mut buf = String::new();
    loop {
        print!("> ");

        std::io::stdout().flush().unwrap();

        buf.clear();
        std::io::stdin().read_line(&mut buf).unwrap();

        if buf.trim() == "exit" {
            exit(0)
        }

        match evaluate_expression(&buf) {
            Ok(result) =>  println!("{result}"),
            Err(error) =>  println!("Errror: {error}"),
        }
    }
}
