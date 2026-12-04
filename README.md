# Juego de Naves

Juego de naves en 2D hecho en Rust con [macroquad](https://macroquad.rs/) y [hecs](https://crates.io/crates/hecs).

## Controles

- **Flechas:** mover y rotar la nave.
- **A:** disparar.

## Roadmap

Mejoras previstas, en orden aproximado.

### Fase 0: Base estable
- Corregir la carga de la fuente para que no dependa de la carpeta de ejecución.
- Quitar el número de vida que se muestra sobre los asteroides.
- Eliminar código de respaldo no utilizado.
- Reemplazar límites fijos en la barra de vida.
- Centralizar constantes de pantalla y de vida.

### Fase 1: Jugabilidad
- Puntaje y récord de la sesión.
- Movimiento basado en el tiempo entre frames.
- Breve invulnerabilidad al reaparecer.
- Pausa con la tecla Escape.
- Dificultad progresiva por oleadas.

### Fase 2: Sensación de juego
- Sonido y música.
- Efectos visuales en explosiones y daño.
- Feedback visual cuando la vida es baja.
- Menú pulido, con pantalla de controles.

### Fase 3: Contenido
- Nuevos enemigos.
- Power-ups.
- Jefe cada cierto número de oleadas.
- Temas visuales por nivel.

### Fase 4: Persistencia y configuración
- Guardar el récord en un archivo local.
- Opciones de volumen y de controles.
- Niveles de dificultad en el menú.

### Fase 5: Calidad técnica
- Tests de la lógica de colisiones, daño, puntaje y oleadas.
- Compilación para navegador (WASM).
- Integración continua con GitHub Actions.
- Renombrar el módulo `entitys` a `entities`.

## Estado

Proyecto en desarrollo. Las fases se van completando según avanza el trabajo.
