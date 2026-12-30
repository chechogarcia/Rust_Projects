fn main() {
    println!("Hello, world!");

    another_function(); //llamar funciones

    print_labeled_measurement(5, 'h'); //Imprime The measurement is: 5h


}

//definir funciones nuevas -- No importa si van antes o despues del main
fn another_function(){
    println!("Another function");
}

//funciones con parametros -- Toca definir el nombre y tipo de dato de cada parametro, para varios parametros separar con comas
fn print_labeled_measurement(value: i32, unit_label: char){
    println!("The measurement is: {value}{unit_label}");
}