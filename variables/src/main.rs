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


    //---------------------------------------------------------------------------------------
    // Variable types
    
    //Integers (unsigned and signed)

    let signed_integer_8_bit: i8 = -128; // Integer of 8 bits (-128 to 127)
    let unsigned_integer_8_bit: u8 = 255; // Positive integer of 8 bits

    println!("{signed_integer_8_bit}");

    /*
    Built-in integer types in Rust

    Length	                Signed	Unsigned
    8-bit	                i8	    u8
    16-bit	                i16	    u16
    32-bit	                i32	    u32
    64-bit	                i64	    u64
    128-bit	                i128	u128
    Architecture-dependent	isize	usize

    Si el numero necesita poder ser negativo se usa signed
    Si no se usa unsigned que toma cualquier numero como positivo

    Signed -> (-2^(n-1) to 2^(n-1)-1) inclusive     i8 = (-128 to 127)
    Unsigned -> (0 to 2^(n-1)-1) inclusive          u8 = (0 to 255)
    
    isize y usize dependen de la arquitectura del computador
        64 bit si esta en un 64-bit architecture
        32 bit si esta en un 32-bit architecture
    */

    let decimal: u32 = 98_222; // Esto es lo mismo que escribir 98222, se usa para entender mejor el numero
    println!("{decimal}"); // Imprime 98222

    // Se pueden usar PREfijos para definir el tipo de dato
    // Para binario se usa 0b
    // Para hexadecimal se usa 0x
    // Para octal se usa 0o
    // Para Byte se usa b

    let binario = 0b1111_0000;
    println!("{binario}"); // Imprime 240

    let hexadecimal = 0xff;
    println!("{hexadecimal}"); // Imprime 255

    //floats
    let decimal1: f32 = 2.0; //float de 32 bits -- f32
    let decimal2 = 2.1; // Default de 64 bits -- f64

    println!("Decimal 32 bits: {decimal1}. \nDecimal 64 bits: {decimal2}.");

    //-------------------------------------------------------------------------------------
    // Operations

    let sum = 5 + 10;
    let difference = 95.5 - 4.3;
    let product = 4 * 30;
    let quotient = 56.7/32.2;
    let truncated = -5/3; // Da -1 (hace division entera)
    let remainder = 43 % 5;

    println!("Suma: {sum}\nResta: {difference}\nMultiplicacion: {product}\nDivision: {quotient}\nDivision entera: -5/3 = {truncated}\nModulo: 43%5 = {remainder}");

    // Booleano
    // Dos formas de escribirlo
    let t = true;
    let f: bool = false;

    // Character
    // Usa comilla simple para caracteres
    let c = 'z';
    let z: char = 'Z';
    let heart_eyed_cat = '😻';
    println!("{heart_eyed_cat}");


    // Compund types
    // Tuples
    //  Fixed size
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (a, b, c) = tup; // asigna los valores de tup a a, b, c respectivamente
    println!("{a}, {b}, {c}"); // Imprime 500, 6.4, 1

    //Tambien se puede acceder directamente a los elementos de la tupla con un punto
    let primer_elemento = tup.0;
    println!("{primer_elemento}"); // Imprime 500

    //Tambien se pueden modificar los valores de una tupla si se define como mut
    let mut tupla2: (i32, i32) = (1, 2);
    // Para ver como se actualizan los valores se pueden definir las variables m y n mutables para que relean lo que hay en tupla despues
    let (mut m, mut n) = tupla2;
    println!("Valores de tupla2: {m}, {n}"); // Imprime 1, 2
    tupla2.0 = 0;
    tupla2.1 += 5;

    (m, n) = tupla2; // Releen y reescriben lo que hay en m y n
    println!("Valores de tupla2: {m}, {n}"); // Imprime 0, 7


    // Arrays
    // Also fixed in size but only one type of data

    let months = ["January", "February", "March", "April", "May", "June", "July",
                "August", "September", "October", "November", "December"];

    // Para definir especificamente el tipo de dato y cantidad de datos de esta forma:

    let a1: [i32; 5] = [1, 2, 3, 4, 5]; // Array de 5 elementos de tipo integer de 32 bits

    let a2 = ["hola"; 5]; // Crea un array de 5 "hola" ["hola", "hola", "hola", "hola", "hola"]

    // Para acceder a los elementos de un array se hace con [indice]

    println!("Primer elemento de a1: {}", a1[0]);

    // Los arrays tambien se pueden modificar como las tuplas
    let mut a3 = [1, 2, 3, 4, 5];
    println!("Primer elemento de a3: {}", a3[0]);

    a3[0] += 7;
    println!("Primer elemento de a3: {}", a3[0]);



    //Ejemplo de error al acceder a un array
    let arreglo = [1, 2, 3, 4, 5];

    let mut index = String::new();

    //leer la linea y asignarla a la variable index
    std::io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line"); // Termina en caso de encontrar un error en la lectura

    // Volver el indice de string a numero usize
    let index: usize = index
        .trim()
        .parse()
        .expect("Not a number"); // SI no es un numero salta error

    let element = arreglo[index];

    println!("El valor del elemento del arreglo en la posicion {index} es: {element}");
    // Si uno ingresa un valor mas de 4 el codigo se paniquea (paniks) y termina porque se esta intentando acceder a memoria que no le corresponde
    
}