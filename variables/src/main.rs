const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3; //las copnstantes son variables que se pueden definir en cuulaquier scope, incluso en el global
// Se definen con la palabra reservada const
// Su valor solo puede ser definido por una expresion constante, no por el resultado de un valor que se consigue al compilar.

fn main() {
    // Las variables son inmutables por defecto
    //let x = 5; //define una variable x inmutable con valor 5

    let mut x = 5; //define una variable x mutable con valor 5
    println!("The value of x is: {x}");
    x = 6; // Si intentamos modificar x por 6 al momento de compilar aparece el siguiente error: cannot assign twice to immutable variable
    println!("The value of x is: {x}");


    println!("Tres horas en segundos es {THREE_HOURS_IN_SECONDS}");
    
    //Shadowing
    //El shadowing es crear una nueva variable con el mismo nombre de una ya existente

    let y = 5; // Definimos una variable y inmutable con valor asociado 5

    let y = y + 1; // Creamos una nueva variable y que crea una "sombra" de la variable original con este nuevo valor asociado
    // En este caso, la "sombra" de y tiene el valor de y (5) + 1 = 6
    // La variable nueva mantiene ese valor hasta que otra le haga sombra o hasta que se acabe el scope en que se definio
    {
        // Estos brackets crean un scope interno nuevo

        let y = y*2; // Hacemos otra sombra de y
        // En este caso y obtiene el valor de (6)*2 = 12
        // Este valor se mantiene durante el scope interno
        println!("El valor de y en el scope interno es {y}");
    }

    // Aqui ya estamos fuera del scope interno, por lo que la variable y vuelve a su valor anterior 6
    println!("El valor de y es {y}");

    // El shadowing no es lo mismo que volver una variable mutable
    // Como el shadowing solo funciona con la palabra reservada ```let```, entonces cada que hacemos un shadowing creamos una nueva variable que al final se vuelve inmutable

    // Otra funcion de let que es diferente a mut es que al usar solo let podemos cambiar el tipo de variable y reusar el mismo nombre
    // Ejemplo:
    let spaces = "       ";     //Esta primera variable es un string
    println!("El string de espacios es {spaces}.");
    
    let spaces = spaces.len();  //Esta segunda variable con el mismo nombre es un entero
    println!("La nueva variable spaces tiene la longitud de espacios de la variable spaces anterior: {spaces}");

    /*
    Si intentamos hacer lo mismo solo con una variable en mut da un error de compilacion porque intentamos cambiarle el tipo de dato a una variable
    Esto no ocurre con el shadowing porque estamos creando una nueva variable con el mismo nombre

    let mut spaces = "       ";
    spaces = spaces.len();

    Esto da error porque no es posible mutar el tipo de variable de una variable ya definida
    */
}