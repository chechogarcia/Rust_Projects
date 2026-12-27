fn main() {
    // Las variables son inmutables por defecto
    //let x = 5; //define una variable x inmutable con valor 5

    let mut x = 5; //define una variable x mutable con valor 5
    println!("The value of x is: {x}");
    x = 6; // Si intentamos modificar x por 6 al momento de compilar aparece el siguiente error: cannot assign twice to immutable variable
    println!("The value of x is: {x}");
}