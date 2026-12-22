# Configurador para Ajazz AK820 Pro

App de Windows para configurar el teclado: teclas F al estilo Lenovo IdeaPad Gaming 3 (con Fn Lock), pantalla, luces, atajos y macros. Es un fork de [deddroid/ak820-rs](https://github.com/deddroid/ak820-rs) (Rust, egui, licencia MIT).

Responder en español. El usuario prueba en el teclado real; Claude no tiene acceso al hardware.

## Reglas de trabajo

- Una función por rama y por PR. No mezclar cambios.
- Los PR van siempre contra `main` de `agustinf03/ak820-rs`. **Nunca contra `deddroid/ak820-rs`**, que es el proyecto original (GitHub lo propone por defecto en los forks).
- Tocar lo menos posible las líneas existentes, para poder traer mejoras del proyecto original sin conflictos.
- No reescribir lo que ya funciona en el proyecto base. Revisar primero si la función ya existe.
- Mantener el `LICENSE` MIT original y los créditos.
- Cada PR termina con una lista corta de pruebas manuales: qué tocar y qué tiene que pasar.
- No dar por terminada una función hasta que el usuario confirme que anduvo en el teclado.
- Antes de cada PR: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- La lógica nueva va en módulos separados de la interfaz, con tests que no necesiten teclado.

## Seguridad del hardware

- Usar solo comandos documentados en `docs/PROTOCOL.md`. Nunca mandar bytes inventados "a ver qué pasa".
- Nunca entrar en modo bootloader (`0C45:7140`) ni flashear firmware.
- No interrumpir una carga de imagen. Si se corta, la pantalla queda cargando hasta desenchufar el teclado.
- Teclas y luces guardadas se graban en la memoria flash (comando `F0`), y las imágenes también se guardan en flash. No hacer escrituras periódicas ni automáticas frecuentes. Para efectos dinámicos de luces, usar el modo en vivo (`20`), que no guarda.
- El teclado no permite leer su configuración: la app recuerda lo último que envió.
- Teclas, luces, imagen y macros quedan guardadas en el teclado al apagarlo. Según pruebas de otro proyecto con el mismo modelo, reposo, respuesta y bloqueos (Win, Alt+F4, Alt+Tab) vuelven a los valores de fábrica.
- El usuario no quiere tener que abrir la app cada vez que prende la PC: lo que necesite un programa residente tiene que arrancar solo con Windows, en la bandeja.

## Datos del teclado

| Dato | Valor |
|---|---|
| Teclado del usuario | `0C45:8009`, revisión USB `0114`, expone `0xFF13` y `0xFF68` (verificado el 21/12/2026) |
| USB por cable | `0C45:8009` o `0C45:800A`, con el selector en modo cable |
| Protocolo soportado | interfaz con usage page `0xFF13` |
| Protocolo NO soportado por esta base | equipos que muestran `0xFF67` y no `0xFF13` |
| Receptor 2.4 GHz | `0C45:FDFD`: teclas, luces, macros y reloj. Sin imágenes ni colores por tecla |
| Bluetooth | no se puede configurar |
| Pantalla | 128 × 128, hasta 140 cuadros por GIF |
| Macros | 3,5 KB en total entre las dos capas |
| Perilla | no se puede reasignar |

- En la capa Fn no se pueden cambiar: Esc, Backspace, Home, `\`, Win y Delete. **Por eso el Fn Lock no puede ir en Fn+Esc.**
- La tecla Fn no llega a Windows. Para que la app detecte Fn+tecla, hay que asignar a esa combinación una tecla que nadie usa (F13 a F24) y escucharla.
- `fn_mode = "toggle"` del firmware cambia la capa Fn entera, no solo la fila F. No es un Fn Lock como el de la Lenovo.
- Las macros de texto del teclado usan distribución estadounidense: ñ, acentos y varios símbolos salen mal con teclado latinoamericano.

## Entorno

- El `.exe` se compila con GitHub Actions (`release.yml`, ejecución manual) y se descarga como artefacto. No hace falta instalar Rust.
- La app se prueba en Windows directo. Un dev container o WSL no ve el teclado USB.
- Cerrar el programa oficial de Ajazz y cualquier otro configurador antes de probar.

## Plan

### Fase 0: validar la base
- [x] Confirmar que el teclado expone `0xFF13`.
- [ ] Probar el lanzamiento oficial de ak820-rs: luces, una tecla, una imagen fija, un GIF.
- [x] Aplicar `perfiles/teclas-multimedia.toml` con ak820-rs v0.5.1: anduvieron todas menos F4 (21/12/2026).
- [x] Crear el fork: https://github.com/agustinf03/ak820-rs
- [x] Habilitar Actions y generar un `.exe` propio (22/12/2026).

### Fase 1: español y teclas Lenovo
- [x] Interfaz en español (`src/gui/es.rs`).
- [ ] Botón "Teclas estilo Lenovo" que carga el mapa de `perfiles/` (hecho en la pestaña Teclas; falta probarlo en el teclado).

### Fase 2: Fn Lock
- [ ] Alternar entre los dos mapas con Fn + Bloq Mayús, vía una tecla F13 a F24.
- [ ] Aviso en pantalla con el estado, y opción en el menú de la bandeja.
- [ ] Evaluar si se puede alternar sin grabar en flash. Si no, limitar la frecuencia.

### Fase 2b: micrófono en F4
`Win+Alt+K` solo funciona si hay una app de llamadas compatible en uso; si no, Windows avisa que no hay aplicaciones compatibles.
- [ ] Asignar F4 a una tecla libre (F13 a F24), escucharla en la app y silenciar o activar el micrófono predeterminado de Windows. (Hecho con F20; falta probarlo en Windows y el teclado.)
- [ ] Mostrar siempre el estado real del micrófono (bandeja y aviso en pantalla), también si lo cambia otro programa. (Hecho; falta probarlo.)
- [ ] Si la app no está abierta, F4 no hace nada: avisarlo en la interfaz. (Hecho; falta probarlo.)

### Fase 3: brillo en monitores externos
- [ ] Las teclas de brillo estándar solo afectan la pantalla de la notebook. Para monitores externos, usar DDC/CI.
- [ ] Elegir qué monitor controla cada tecla, o todos juntos.

### Fase 4: combinaciones de letras
- [ ] Expansión de texto en la app (por ejemplo `;mail` escribe el correo), con ñ y acentos.
- [ ] Atajos globales: abrir programas, carpetas o sitios.
- [ ] No guardar ni registrar nunca lo que se escribe. No enviar nada por red.
- [ ] Pausa rápida y lista de programas excluidos (gestores de contraseñas, bancos, juegos).

### Fase 5: pantalla y extras
- [ ] Mostrar en la pestaña de pantalla los formatos y límites: PNG, JPG, BMP, WebP fijo y GIF; 140 cuadros; 30 a 500 ms por cuadro.
- [ ] Galería de imágenes y GIF guardados, con cambio en un clic.
- [ ] Perfiles por programa.
- [ ] Luces como aviso (Fn Lock, micrófono silenciado, temporizador), en modo en vivo.
- [ ] Exportar e importar toda la configuración.
