# MiniKV

## Introducción

Los **key–value stores (KVS)** son una de las estructuras de persistencia más utilizadas en sistemas modernos debido a su simplicidad, eficiencia y escalabilidad.

Este proyecto consiste en la implementación de un **mini KVS persistente** en **Rust** llamado `minikv`. El sistema permite almacenar pares clave–valor utilizando un archivo de log donde se registran todas las operaciones, además de soportar la creación de snapshots que permiten compactar dicho log.

---

## Interfaz

El programa se ejecuta mediante la línea de comandos y soporta los siguientes comandos principales:

* `set`
* `get`
* `length`
* `snapshot`

### Comando `set`

Asocia un valor a una clave. Si se omite el valor, se desasocia la clave (**unset**).

```bash
minikv set <clave> <valor>

```

**Ejemplo:**

```bash
$ minikv set clave1 valor1
OK

$ minikv set clave2 valor2
OK

$ minikv set clave2
OK

```

### Comando `get`

Obtiene el valor asociado a una clave específica.

```bash
minikv get <clave>

```

**Ejemplo:**

```bash
$ minikv get clave1
valor1

$ minikv get clave2
NOT FOUND

```

### Comando `length`

Devuelve la cantidad total de claves que tienen un valor asociado actualmente.

```bash
$ minikv length
1

$ minikv set clave1
OK

$ minikv length
0

```

### Comando `snapshot`

Genera un snapshot del estado actual y compacta el log para optimizar el espacio.

```bash
$ minikv snapshot
```
---

## Persistencia

El sistema utiliza dos archivos en el directorio actual para persistir la información:

1. `.minikv.log`: Contiene todas las operaciones de escritura (append-only) desde el último snapshot.
2. `.minikv.data`: Contiene el estado completo y consolidado del store.

### Proceso de Snapshot

Para generar un snapshot, el sistema debe seguir estos pasos:

1. Leer `.minikv.data` (si existe) y cargar los datos en memoria.
2. Leer `.minikv.log` y aplicar secuencialmente todas las operaciones registradas.
3. Persistir el estado final consolidado nuevamente en `.minikv.data`.
4. **Truncar** el archivo `.minikv.log`.

---

## Restricciones

* **Manejo de Errores:** No se permite el uso de `panic!()`, `.unwrap()` o `.expect()`. Todo error debe manejarse de forma idiomática.
* **Salida del programa:** No se permite el uso de `exit()`. El programa debe finalizar naturalmente al cerrar el scope de `main`.
* **Memoria:** Prohibido el uso del módulo `mem`. Se debe evitar el uso excesivo de `.clone()` y `.copy()` para respetar las reglas de *ownership*.

---

## Requerimientos No Funcionales

* **Lenguaje:** Desarrollado en la versión estable de **Rust (1.94)**.
* **Biblioteca Estándar:** Solo se permite el uso de la `std`. No se permiten *crates* externos.
* **Calidad de Código:** * Cero *warnings* del compilador y de `clippy`.
* Formateado con `cargo fmt`.
* Documentación completa con `cargo doc`.
* Bloques `unsafe` prohibidos.


* **Estructura:**
* Funciones de máximo **30 líneas**.
* Cada tipo de dato (`struct`, `enum`) en un archivo/módulo independiente.
* Implementación de tests unitarios obligatoria.


* **Entorno:** Compatible con ambientes **Unix / Linux**.

---
