use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {

    println!("Guess the number!!"); //println! es una macro

    let secret_number = rand::thread_rng().gen_range(1..=100);

    // println!("The secret number is: {secret_number}"); for testing

    loop { // Esta linea crea un loop infinito

        println!("Please input your guess.");

        let mut guess = String::new(); //define guess como una variable mutable de tipo String
        
        io::stdin()
            .read_line(&mut guess) //Lee el input y lo manda a la direccion de la variable guess
            .expect("Failed to read line");

        //Creamos una "nueva" variable guess que va a existir a la vez que la variable guess anterior con un nuevo valor, en este caso le vamos a cambiar el tipo de informacion de string a integer. Esto se llama shadowing.
        //guess.trim() agarra la variable guess original y le quita los espacios al inicio y final /n o /r/n en Windows despues de hacer enter en el input
        //.parse convierte el string a numero si el string es una cadena de caracteres que logicamente pueden ser un numero, si funciona el metodo parse devuleve un Result type Ok y expect devuelve el valor ingresado, si no parse devuelve un error y expect devuelve el mensaje que le pusimos

        //let guess: u32 = guess.trim().parse().expect("Please type a number!"); //Vuelve la variable guess en un unsigned integer de 32 bits o imprime un mensaje de excepcion para que se incluya un numero.

        //Para evitar que el programa se crashee con una sola respuesta que no se puede cambiar a numero modificamos el expect por una match
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num, //devuelve el numero si sí se puede convertir
            Err(_) => { println!("Input a number please\n"); continue}, //Si encuentras cualquier error (_ significa cualquier error) entonces el coninue hace que se salte todo el loop y vuelva al inicio para pedir otro numero
        };
        println!("You guessed {guess}");

        match guess.cmp(&secret_number) { //compara guess con la referencia de secret number
            Ordering::Less => println!("Too small!\n"),
            Ordering::Greater => println!("Too big!\n"),
            Ordering::Equal => {
                println!("You win!");
                break; // rompe el loop cuando acertamos la respuesta
            }
        }
    }
}