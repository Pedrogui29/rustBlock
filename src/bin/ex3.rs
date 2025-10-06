// src/main.rs

fn main() {
    // 2. Declare uma variável chamada num com o valor 5.
    // Por padrão, ela é imutável.
    let num = 5;
    println!("O valor inicial de num é: {}", num);

    // 3. Faça um shadowing da variável num para aumentar seu valor em 3.
    // Aqui, estamos criando uma NOVA variável 'num' que "sombreia" a anterior.
    // A primeira 'num' (com valor 5) deixa de ser acessível a partir daqui.
    let num = num + 3; // O 'num' da direita é o de valor 5. O da esquerda é o novo.
    println!("Após o primeiro shadowing (num + 3), num é: {}", num);

    // 4. Faça outro shadowing para multiplicar seu valor por 2.
    // Criamos mais uma NOVA variável 'num', que sombreia a de valor 8.
    let num = num * 2; // O 'num' da direita é o de valor 8.
    println!("Após o segundo shadowing (num * 2), num é: {}", num);

    // 5. Imprima o valor final de num.
    println!("----------------------------------");
    println!("O valor final de num é: {}", num);
}


fn main() {
    // Declara UMA ÚNICA variável MUTÁVEL num.
    let mut num = 5;
    println!("O valor inicial de num é: {}", num);

    // MODIFICA o valor da variável existente.
    // Não estamos criando uma nova variável.
    num = num + 3;
    println!("Após modificar (num + 3), num é: {}", num);

    // MODIFICA o valor da mesma variável novamente.
    num = num * 2;
    println!("Após modificar (num * 2), num é: {}", num);

    println!("----------------------------------");
    println!("O valor final de num é: {}", num);
}