#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

// Nodo del árbol AVL
struct Nodo {
    libro: Libro,

    // Hijos izquierdo y derecho
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,

    // Guarda la altura del nodo
    altura: i32,
}

impl Nodo {

    // Crea un nuevo nodo
    fn nuevo(libro: Libro) -> Self {

        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// Obtiene la altura de un nodo
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {

    // as_ref() permite acceder por referencia
    nodo.as_ref().map_or(0, |n| n.altura)
}

// Actualiza la altura del nodo
fn actualizar_altura(nodo: &mut Nodo) {

    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

// Calcula el balance del nodo
fn obtener_balance(nodo: &Nodo) -> i32 {

    obtener_altura(&nodo.izquierdo)
        - obtener_altura(&nodo.derecho)
}

// Rotación simple derecha
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {

    // take() mueve el hijo y deja None
    let mut x = y.izquierdo.take()
        .expect("Hijo izquierdo ausente");

    y.izquierdo = x.derecho.take();

    actualizar_altura(&mut y);

    x.derecho = Some(y);

    actualizar_altura(&mut x);

    x
}

// Rotación simple izquierda
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {

    let mut y = x.derecho.take()
        .expect("Hijo derecho ausente");

    x.derecho = y.izquierdo.take();

    actualizar_altura(&mut x);

    y.izquierdo = Some(x);

    actualizar_altura(&mut y);

    y
}

// Inserta un nuevo libro
fn insertar(
    nodo_opt: Option<Box<Nodo>>,
    libro: Libro
) -> Box<Nodo> {

    let mut nodo = match nodo_opt {

        None => return Box::new(
            Nodo::nuevo(libro)
        ),

        Some(n) => n,
    };

    let isbn_nuevo = libro.isbn;

    // Inserción normal BST
    if isbn_nuevo < nodo.libro.isbn {

        nodo.izquierdo = Some(
            insertar(
                nodo.izquierdo.take(),
                libro
            )
        );

    } else if isbn_nuevo > nodo.libro.isbn {

        nodo.derecho = Some(
            insertar(
                nodo.derecho.take(),
                libro
            )
        );

    } else {

        return nodo;
    }

    actualizar_altura(&mut nodo);

    let balance = obtener_balance(&nodo);

    // LEFT LEFT
    if balance > 1
        && isbn_nuevo <
        nodo.izquierdo.as_ref().unwrap().libro.isbn {

        return rotar_derecha(nodo);
    }

    // RIGHT RIGHT
    if balance < -1
        && isbn_nuevo >
        nodo.derecho.as_ref().unwrap().libro.isbn {

        return rotar_izquierda(nodo);
    }

    // LEFT RIGHT
    if balance > 1
        && isbn_nuevo >
        nodo.izquierdo.as_ref().unwrap().libro.isbn {

        let hijo_izq =
            nodo.izquierdo.take().unwrap();

        nodo.izquierdo =
            Some(rotar_izquierda(hijo_izq));

        return rotar_derecha(nodo);
    }

    // RIGHT LEFT
    if balance < -1
        && isbn_nuevo <
        nodo.derecho.as_ref().unwrap().libro.isbn {

        let hijo_der =
            nodo.derecho.take().unwrap();

        nodo.derecho =
            Some(rotar_derecha(hijo_der));

        return rotar_izquierda(nodo);
    }

    nodo
}

// Busca un libro por ISBN
fn buscar(
    nodo: &Option<Box<Nodo>>,
    isbn: u32
) -> Option<&Libro> {

    match nodo {

        None => None,

        Some(n) => {

            if isbn == n.libro.isbn {

                Some(&n.libro)

            } else if isbn < n.libro.isbn {

                buscar(&n.izquierdo, isbn)

            } else {

                buscar(&n.derecho, isbn)
            }
        }
    }
}

// Busca el menor nodo del subárbol derecho
fn obtener_minimo(
    nodo: &Box<Nodo>
) -> Libro {

    let mut actual = nodo;

    while let Some(ref izq) = actual.izquierdo {

        actual = izq;
    }

    actual.libro.clone()
}

// Elimina un nodo del árbol
fn eliminar(
    nodo_opt: Option<Box<Nodo>>,
    isbn: u32
) -> Option<Box<Nodo>> {

    let mut nodo = match nodo_opt {

        None => return None,

        Some(n) => n,
    };

    // Buscar el nodo
    if isbn < nodo.libro.isbn {

        nodo.izquierdo = eliminar(
            nodo.izquierdo.take(),
            isbn
        );

    } else if isbn > nodo.libro.isbn {

        nodo.derecho = eliminar(
            nodo.derecho.take(),
            isbn
        );

    } else {

        // Nodo hoja
        if nodo.izquierdo.is_none()
            && nodo.derecho.is_none() {

            return None;
        }

        // Nodo con un hijo
        if nodo.izquierdo.is_none() {

            return nodo.derecho;
        }

        if nodo.derecho.is_none() {

            return nodo.izquierdo;
        }

        // Nodo con dos hijos
        let sucesor = obtener_minimo(
            nodo.derecho.as_ref().unwrap()
        );

        nodo.libro = sucesor.clone();

        nodo.derecho = eliminar(
            nodo.derecho.take(),
            sucesor.isbn,
        );
    }

    actualizar_altura(&mut nodo);

    let balance = obtener_balance(&nodo);

    // LEFT LEFT
    if balance > 1
        && obtener_balance(
            nodo.izquierdo.as_ref().unwrap()
        ) >= 0 {

        return Some(rotar_derecha(nodo));
    }

    // LEFT RIGHT
    if balance > 1
        && obtener_balance(
            nodo.izquierdo.as_ref().unwrap()
        ) < 0 {

        let hijo_izq =
            nodo.izquierdo.take().unwrap();

        nodo.izquierdo =
            Some(rotar_izquierda(hijo_izq));

        return Some(rotar_derecha(nodo));
    }

    // RIGHT RIGHT
    if balance < -1
        && obtener_balance(
            nodo.derecho.as_ref().unwrap()
        ) <= 0 {

        return Some(rotar_izquierda(nodo));
    }

    // RIGHT LEFT
    if balance < -1
        && obtener_balance(
            nodo.derecho.as_ref().unwrap()
        ) > 0 {

        let hijo_der =
            nodo.derecho.take().unwrap();

        nodo.derecho =
            Some(rotar_derecha(hijo_der));

        return Some(rotar_izquierda(nodo));
    }

    Some(nodo)
}

// Estadísticas del árbol
fn estadisticas(
    nodo: &Option<Box<Nodo>>
) -> (i32, i32, Option<&Libro>) {

    match nodo {

        None => (0, 0, None),

        Some(n) => {

            let (alt_izq, cant_izq, _) =
                estadisticas(&n.izquierdo);

            let (alt_der, cant_der, libro_der) =
                estadisticas(&n.derecho);

            let altura =
                1 + std::cmp::max(
                    alt_izq,
                    alt_der
                );

            let cantidad =
                1 + cant_izq + cant_der;

            // El mayor ISBN está más a la derecha
            let mayor = if libro_der.is_some() {

                libro_der

            } else {

                Some(&n.libro)
            };

            (altura, cantidad, mayor)
        }
    }
}

// Imprime el árbol
fn imprimir(
    nodo: &Option<Box<Nodo>>,
    nivel: usize
) {

    if let Some(n) = nodo {

        imprimir(&n.derecho, nivel + 1);

        println!(
            "{:indent$}[ISBN: {}] {}",
            "",
            n.libro.isbn,
            n.libro.titulo,
            indent = nivel * 4
        );

        imprimir(&n.izquierdo, nivel + 1);
    }
}

fn main() {

    let mut raiz: Option<Box<Nodo>> = None;

    let datos = vec![
        (10, "El Quijote"),
        (20, "1984"),
        (30, "Hamlet"),
        (5, "Fahrenheit 451"),
        (2, "La Odisea"),
        (25, "El Principito"),
    ];

    println!("--- SISTEMA AVL ---");

    // Insertar libros
    for (isbn, titulo) in datos {

        let libro = Libro {
            isbn,
            titulo: titulo.to_string(),
        };

        raiz = Some(
            insertar(
                raiz.take(),
                libro
            )
        );
    }

    // Mostrar árbol
    println!("\n--- ARBOL AVL ---");

    imprimir(&raiz, 0);

    // Buscar libro existente
    println!("\n--- BUSQUEDA ---");

    match buscar(&raiz, 25) {

        Some(libro) => {
            println!(
                "Libro encontrado: {:?}",
                libro
            );
        }

        None => {
            println!("Libro no encontrado");
        }
    }

    // Buscar libro inexistente
    match buscar(&raiz, 99) {

        Some(libro) => {
            println!(
                "Libro encontrado: {:?}",
                libro
            );
        }

        None => {
            println!("Libro no encontrado");
        }
    }

    // Eliminar libro
    println!("\n--- ELIMINAR ISBN 20 ---");

    raiz = eliminar(
        raiz.take(),
        20
    );

    imprimir(&raiz, 0);

    // Estadísticas
    println!("\n--- ESTADISTICAS ---");

    let (
        altura,
        cantidad,
        mayor
    ) = estadisticas(&raiz);

    println!("Altura total: {}", altura);

    println!("Cantidad nodos: {}", cantidad);

    if let Some(libro) = mayor {

        println!(
            "Mayor ISBN: {} - {}",
            libro.isbn,
            libro.titulo
        );
    }
}

/*

PRUEBA DE ESCRITORIO

Insertar:
[10, 20, 30, 5, 2, 25]

1)

10

2)

10
  \
   20

3) Rotación izquierda en 10

    20
   /  \
 10    30

4)

      20
     /  \
   10    30
  /
 5

5) Rotación derecha en 10

       20
      /  \
     5    30
    / \
   2  10

6)

        20
       /  \
      5    30
     / \   /
    2  10 25

*/
