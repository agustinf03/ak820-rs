//! Spanish (Rioplatense, voseo) translations, looked up by the English text of `t()`.
//! Key names and whatever ends up in a profile stay untranslated.

/// The Spanish text for `en`, or `None` to show the English one.
pub fn lookup(en: &str) -> Option<&'static str> {
    Some(match en {
        // Sidebar and tray
        "Lighting" => "Luces",
        "Key colors" => "Colores",
        "Keys" => "Teclas",
        "Macros" => "Macros",
        "Screen" => "Pantalla",
        "System" => "Sistema",
        "Profiles" => "Perfiles",
        "Shortcuts" => "Atajos",
        "About" => "Acerca de",
        "configurator" => "configurador",
        "Open AK820 Pro" => "Abrir AK820 Pro",
        "(no saved profiles)" => "(no hay perfiles guardados)",
        "Quit" => "Salir",
        "The system tray is not available" => "La bandeja del sistema no está disponible",

        // Status bar and log
        "Looking for the keyboard…" => "Buscando el teclado…",
        "Connected via USB cable" => "Conectado por cable USB",
        "Connected via 2.4 GHz receiver" => "Conectado por receptor 2.4 GHz",
        "On Bluetooth: use the cable or the receiver" => "En Bluetooth: usá el cable o el receptor",
        "Keyboard not found" => "No se encontró el teclado",
        "Missing permissions to access the keyboard" => "Faltan permisos para acceder al teclado",
        "Error" => "Error",
        "🔑 Grant access" => "🔑 Dar acceso",
        "Install the udev rule (asks for the administrator password)" => {
            "Instala la regla udev (pide la contraseña de administrador)"
        }
        "Installing udev rule" => "Instalando la regla udev",
        "📜 Log" => "📜 Registro",
        "Log" => "Registro",
        "done" => "listo",
        "Could not save the state" => "No se pudo guardar el estado",
        "Could not save the settings" => "No se pudieron guardar las preferencias",
        "Works only with the USB cable" => "Solo funciona con el cable USB",

        // Lighting
        "Lighting effects" => "Efectos de luces",
        "The keyboard's built-in effects, saved in its memory." => {
            "Los efectos que trae el teclado, guardados en su memoria."
        }
        "Effect" => "Efecto",
        "Parameters" => "Ajustes",
        "Color" => "Color",
        "Rainbow" => "Arcoíris",
        "this effect always uses every color" => "este efecto siempre usa todos los colores",
        "Brightness" => "Brillo",
        "Speed" => "Velocidad",
        "Direction" => "Dirección",
        "this effect has no direction" => "este efecto no tiene dirección",
        "✔ Apply" => "✔ Aplicar",
        "← Leftward" => "← Hacia la izquierda",
        "Rightward →" => "Hacia la derecha →",
        "↑ Upward" => "↑ Hacia arriba",
        "↓ Downward" => "↓ Hacia abajo",
        "Off" => "Apagado",
        "Static" => "Fijo",
        "Single on" => "Tecla encendida",
        "Single off" => "Tecla apagada",
        "Glittering" => "Destellos",
        "Falling" => "Lluvia",
        "Colourful" => "Colorido",
        "Breath" => "Respiración",
        "Spectrum" => "Espectro",
        "Outward" => "Hacia afuera",
        "Scrolling" => "Desplazamiento",
        "Rolling" => "Ola",
        "Rotating" => "Rotación",
        "Explode" => "Explosión",
        "Launch" => "Lanzamiento",
        "Ripples" => "Ondas",
        "Flowing" => "Flujo",
        "Pulsating" => "Pulso",
        "Tilt" => "Diagonal",
        "Shuttle" => "Vaivén",
        "Per key" => "Por tecla",

        // Per-key colors
        "Per-key colors" => "Colores por tecla",
        "Click: paint with the brush · right-click: back to the base color. Cable only." => {
            "Clic: pintá con el pincel · clic derecho: volvé al color base. Solo por cable."
        }
        "Tools" => "Herramientas",
        "Brush" => "Pincel",
        "Base color" => "Color base",
        "Quick fills" => "Rellenos rápidos",
        "All with the brush" => "Todo con el pincel",
        "Clear painted keys" => "Borrar teclas pintadas",
        "WASD + arrows" => "WASD + flechas",
        "✔ Apply colors" => "✔ Aplicar colores",
        "▶ Live rainbow demo (10 s)" => "▶ Demo arcoíris en vivo (10 s)",
        "Real-time animation, not saved" => "Animación en tiempo real, no se guarda",
        "Live demo" => "Demo en vivo",

        // Key remapping
        "Key remapping" => "Reasignación de teclas",
        "Changes are saved in the keyboard and work on every computer." => {
            "Los cambios se guardan en el teclado y andan en cualquier compu."
        }
        "Layer:" => "Capa:",
        "Normal" => "Normal",
        "Key" => "Tecla",
        "Click a key on the keyboard above." => "Hacé clic en una tecla del teclado de arriba.",
        "Key / shortcut" => "Tecla / atajo",
        "Media" => "Multimedia",
        "Mouse" => "Mouse",
        "Several keys at once" => "Varias teclas a la vez",
        "Type text" => "Escribir texto",
        "Saved macro" => "Macro guardada",
        "Original" => "Original",
        "Left click" => "Clic izquierdo",
        "Right click" => "Clic derecho",
        "Middle click" => "Clic central",
        "Wheel up" => "Rueda arriba",
        "Wheel down" => "Rueda abajo",
        "The key goes back to its factory function." => "La tecla vuelve a su función de fábrica.",
        "Text to type (US layout)" => "Texto a escribir (distribución de EE. UU.)",
        "No macros: create one in the Macros tab." => "No hay macros: creá una en la pestaña Macros.",
        "Assign" => "Asignar",
        "Reset key" => "Restaurar tecla",
        "Fn layer remaps" => "Reasignaciones de la capa Fn",
        "Normal layer remaps" => "Reasignaciones de la capa normal",
        "None: factory layout." => "Ninguna: como viene de fábrica.",
        "Remove" => "Quitar",
        "⬆ Send keys and macros" => "⬆ Enviar teclas y macros",
        "Remapping and macros" => "Reasignaciones y macros",
        "Discard changes" => "Descartar cambios",
        "Clear this layer" => "Vaciar esta capa",
        "● changes not sent" => "● cambios sin enviar",

        // Lenovo style keys ("Mute", "Calculator", etc. are under Shortcuts)
        "Lenovo style keys" => "Teclas estilo Lenovo",
        "Media keys first" => "Multimedia directo",
        "F1 to F12 first" => "F1 a F12 directo",
        "Neither matches the current map" => "Ninguna coincide con el mapa actual",
        "Choosing one only changes the map here: send it with \"Send keys and macros\"." => {
            "Elegir una solo cambia el mapa acá: envialo con \"Enviar teclas y macros\"."
        }
        "Alone" => "Sola",
        "With Fn" => "Con Fn",
        "factory" => "de fábrica",
        "Mute microphone (only in a call)" => "Silenciar micrófono (solo en llamada)",
        "Switch display / project" => "Cambiar de pantalla / proyectar",
        "Screen snip" => "Recorte de pantalla",

        // Microphone key
        "Mute microphone (with the app open)" => "Silenciar micrófono (con la app abierta)",
        "What each key does" => "Qué hace cada tecla",
        "Microphone on" => "Micrófono activado",
        "Microphone muted" => "Micrófono silenciado",
        "Only one microphone is muted" => "Solo un micrófono está silenciado",
        "No microphone found" => "No se encontró ningún micrófono",
        "Could not read the microphone" => "No se pudo leer el micrófono",
        "Could not change the microphone" => "No se pudo cambiar el micrófono",
        "Another program is using F20: F4 will not mute the microphone" => {
            "Otro programa está usando F20: F4 no va a silenciar el micrófono"
        }
        "Could not listen for F20" => "No se pudo escuchar F20",
        "The app only mutes the microphone on Windows." => "La app solo silencia el micrófono en Windows.",
        "For F4 to work after a restart, turn on \"Start with the computer\" in System." => {
            "Para que F4 ande después de reiniciar, activá \"Arrancar con la compu\" en Sistema."
        }

        // Macros
        "✔ On the keyboard" => "✔ En el teclado",
        "⬆ Not sent yet" => "⬆ Sin enviar",
        "No key" => "Sin tecla",
        "Keys, text and clicks played by a key. Assign each macro to a key here or in the Keys tab." => {
            "Teclas, texto y clics que ejecuta una tecla. Asigná cada macro acá o en la pestaña Teclas."
        }
        "copy-paste" => "copiar-pegar",
        "signature" => "firma",
        "fast click" => "clic rápido",
        "text:Best regards" => "text:Saludos cordiales",
        "Your macros" => "Tus macros",
        "No macros yet. A macro plays keys, text and clicks when you press the key it's assigned to." => {
            "Todavía no hay macros. Una macro ejecuta teclas, texto y clics cuando apretás su tecla."
        }
        "no key" => "sin tecla",
        "➕ New macro" => "➕ Nueva macro",
        "Keyboard memory used by macros" => "Memoria del teclado usada por las macros",
        "macro" => "macro",
        // Typed by the keyboard and stored in the profile (US layout).
        "Hello!" => "Hello!",
        "Edit macro" => "Editar macro",
        "Name" => "Nombre",
        "Played by" => "Se activa con",
        "no key yet: assign one so the keyboard receives it" => {
            "todavía sin tecla: asignale una para que el teclado la reciba"
        }
        "Remove from this key" => "Quitar de esta tecla",
        "Normal layer" => "Capa normal",
        "choose a key" => "elegí una tecla",
        "Assign to this key" => "Asignar a esta tecla",
        "replaces" => "reemplaza",
        "Mode" => "Modo",
        "Once" => "Una vez",
        "Repeat N times" => "Repetir N veces",
        "Start/stop" => "Iniciar/frenar",
        "While held" => "Mientras la apretás",
        "One event per press" => "Un evento por pulsación",
        "Repetitions" => "Repeticiones",
        "The keyboard counts up to" => "El teclado cuenta hasta",
        "times" => "veces",
        "the steps are copied" => "los pasos se copian",
        "times in its memory" => "veces en su memoria",
        "Steps" => "Pasos",
        "Remove step" => "Quitar paso",
        "Add at least one step." => "Agregá al menos un paso.",
        "➕ Add step" => "➕ Agregar paso",
        "🗑 Delete macro" => "🗑 Borrar macro",
        "Enter a name" => "Escribí un nombre",
        "Another macro has this name" => "Ya hay otra macro con ese nombre",
        "Space" => "Espacio",
        "Knob" => "Perilla",

        // Macro summary, built from pieces: "Apretá Ctrl+C durante 100 ms, esperá 50 ms."
        "left" => "izquierdo",
        "right" => "derecho",
        "middle" => "central",
        "for" => "durante",
        "press" => "apretá",
        "type “" => "escribí “",
        "”" => "”",
        "hold" => "mantené",
        "release" => "soltá",
        "wait" => "esperá",
        "hold the" => "mantené el botón",
        "release the" => "soltá el botón",
        "mouse button" => "del mouse",
        "and" => "y",
        "more steps" => "pasos más",
        "Once per press." => "Una vez por pulsación.",
        "Repeated" => "Se repite",
        "times per press." => "veces por pulsación.",
        "Starts and stops with each press." => "Arranca y frena con cada pulsación.",
        "Repeats while the key is held." => "Se repite mientras tengas la tecla apretada.",
        "One event per press." => "Un evento por pulsación.",

        // Macro step editor
        "Press keys" => "Apretar teclas",
        "Wait" => "Esperar",
        "Mouse click" => "Clic del mouse",
        "Hold a key down" => "Mantener una tecla",
        "Release a key" => "Soltar una tecla",
        "Hold a mouse button" => "Mantener un botón del mouse",
        "Release a mouse button" => "Soltar un botón del mouse",
        "How long it stays pressed" => "Cuánto tiempo queda apretado",
        "Press" => "Apretar",
        "held " => "durante ",
        "Type" => "Escribir",
        "Text (US layout)" => "Texto (distribución de EE. UU.)",
        "each key " => "cada tecla ",
        "Hold down" => "Mantener",
        "Release" => "Soltar",
        "Click" => "Clic",
        "Hold mouse button" => "Mantener el botón del mouse",
        "Release mouse button" => "Soltar el botón del mouse",
        "Write the text to type" => "Escribí el texto a tipear",
        "This app can't send mouse clicks in AK820 macros" => {
            "Esta app no puede enviar clics del mouse en las macros de la AK820"
        }

        // Screen
        "no image" => "sin imagen",
        "Image or animated GIF on the 128×128 screen. Drop a file on the window, paste it (Ctrl+V) or pick one." => {
            "Imagen o GIF animado en la pantalla de 128×128. Arrastrá un archivo, pegalo (Ctrl+V) o elegilo."
        }
        "Preview" => "Vista previa",
        "Drag to move the image · scroll to zoom" => "Arrastrá para mover la imagen · rueda para el zoom",
        "Image" => "Imagen",
        "📂 Choose image…" => "📂 Elegir imagen…",
        "Images" => "Imágenes",
        "Fit:" => "Ajuste:",
        "Crop" => "Recortar",
        "Black bars" => "Bandas negras",
        "Stretch" => "Estirar",
        "Reset" => "Centrar",
        "⬆ Send to screen" => "⬆ Enviar a la pantalla",
        "Sending to screen" => "Enviando a la pantalla",
        "🕒 Show clock" => "🕒 Mostrar reloj",
        "Drop the image for the screen" => "Soltá la imagen para la pantalla",

        // System
        "Application" => "Aplicación",
        "Language" => "Idioma",
        "Theme" => "Tema",
        "Same as the system" => "Igual que el sistema",
        "Light" => "Claro",
        "Dark" => "Oscuro",
        "Startup" => "Inicio",
        "Start with the computer (in the tray)" => "Arrancar con la compu (en la bandeja)",
        "Could not change the startup setting" => "No se pudo cambiar el inicio automático",
        "Closing the window" => "Al cerrar la ventana",
        "Keep running in the tray" => "Seguir en la bandeja",
        "The icon in the system tray reopens the window and switches profile. On GNOME it needs the AppIndicator extension." => {
            "El ícono de la bandeja reabre la ventana y cambia de perfil. En GNOME necesita la extensión AppIndicator."
        }
        "Sync the screen clock when the app starts" => "Poner en hora el reloj de la pantalla al abrir la app",
        "Clock, power saving and key behavior." => "Reloj, ahorro de energía y comportamiento de las teclas.",
        "Clock" => "Reloj",
        "Screen clock" => "Reloj de la pantalla",
        "%Y-%m-%d  %H:%M:%S" => "%d/%m/%Y  %H:%M:%S",
        "🕒 Sync with the PC" => "🕒 Sincronizar con la PC",
        "Settings" => "Configuración",
        "Sleep (on battery)" => "Reposo (con batería)",
        "Never" => "Nunca",
        "Fn key" => "Tecla Fn",
        "Hold" => "Mantener apretada",
        "Toggle" => "Alternar",
        "Polling rate" => "Frecuencia de sondeo",
        "Rollover" => "Rollover",
        "N-key rollover (NKRO)" => "N-key rollover (NKRO)",
        "Swap WASD with the arrow keys" => "Intercambiar WASD con las flechas",
        "Debounce" => "Antirrebote",
        "1 fast · 5 slow" => "1 rápido · 5 lento",
        "Block" => "Bloquear",
        "✔ Apply settings" => "✔ Aplicar configuración",
        "System settings" => "Configuración del sistema",
        "Battery" => "Batería",
        "🔋 Read battery" => "🔋 Leer batería",
        "Available only with the 2.4 GHz receiver" => "Solo disponible con el receptor 2.4 GHz",
        "Level not available (keyboard asleep?)" => "Nivel no disponible (¿teclado en reposo?)",

        // Profiles
        "Saved profiles" => "Perfiles guardados",
        "A profile holds everything: lighting, per-key colors, remaps, macros, screen and settings. Apply switches the keyboard to it in one click (also from the tray menu)." => {
            "Un perfil guarda todo: luces, colores por tecla, reasignaciones, macros, pantalla y configuración. Aplicar pasa el teclado a ese perfil con un clic (también desde el menú de la bandeja)."
        }
        "Profile" => "Perfil",
        "is already in use: nothing to send" => "ya está en uso: no hay nada para enviar",
        "New profile name" => "Nombre del perfil nuevo",
        "💾 Overwrite" => "💾 Sobrescribir",
        "💾 Save current configuration" => "💾 Guardar la configuración actual",
        "Saves what was last sent to the keyboard (unsent edits are not included)" => {
            "Guarda lo último que se envió al teclado (sin los cambios no enviados)"
        }
        "No saved profiles yet." => "Todavía no hay perfiles guardados.",
        "● active" => "● activo",
        "Cancel" => "Cancelar",
        "Delete" => "Borrar",
        "Rename" => "Cambiar nombre",
        "Replace with the current configuration" => "Reemplazar con la configuración actual",
        "✔ In use" => "✔ En uso",
        "The keyboard already has this configuration. Use \"Resend everything\" to send it again anyway." => {
            "El teclado ya tiene esta configuración. Usá \"Reenviar todo\" para mandarla igual."
        }
        "▶ Apply" => "▶ Aplicar",
        "Save, load and resend the whole configuration (TOML files, compatible with the CLI)." => {
            "Guardá, cargá y reenviá toda la configuración (archivos TOML, compatibles con la CLI)."
        }
        "Files" => "Archivos",
        "📂 Import and apply…" => "📂 Importar y aplicar…",
        "Apply profile" => "Aplicar perfil",
        "💾 Export…" => "💾 Exportar…",
        "ak820-profile.toml" => "ak820-perfil.toml",
        "Profile exported to" => "Perfil exportado a",
        "Read from keyboard" => "Leer del teclado",
        "⬇ Read from keyboard" => "⬇ Leer del teclado",
        "Read configuration directly from the keyboard" => "Lee la configuración directamente del teclado",
        "🔁 Resend everything" => "🔁 Reenviar todo",
        "Send the last saved configuration to the keyboard again" => {
            "Vuelve a enviar al teclado la última configuración guardada"
        }
        "Resending configuration" => "Reenviando la configuración",
        "Factory reset" => "Restablecer de fábrica",
        "Removes remaps and macros, restores the rainbow wave and the default settings." => {
            "Borra reasignaciones y macros, y vuelve a la ola arcoíris y a la configuración de fábrica."
        }
        "Reset…" => "Restablecer…",
        "Are you sure?" => "¿Seguro?",
        "Yes, reset" => "Sí, restablecer",
        "Saved configuration" => "Configuración guardada",
        "(empty)" => "(vacía)",
        "empty" => "vacío",
        "per-key colors" => "colores por tecla",
        "remaps" => "reasignaciones",
        "screen image" => "imagen de pantalla",

        // Shortcuts
        "Keyboard shortcuts" => "Atajos del teclado",
        "Combinations that work on the keyboard by itself, from the AJAZZ manual. A key remapped on the Fn layer replaces its combination." => {
            "Combinaciones que hace el teclado solo, según el manual de AJAZZ. Una tecla reasignada en la capa Fn reemplaza su combinación."
        }
        "Connection" => "Conexión",
        "Keys and system" => "Teclas y sistema",
        "F keys with Fn" => "Teclas F con Fn",
        "remapped" => "reasignada",
        "Next lighting effect" => "Siguiente efecto de luces",
        "Brighter" => "Más brillo",
        "Dimmer" => "Menos brillo",
        "Faster effect" => "Efecto más rápido",
        "Slower effect" => "Efecto más lento",
        "Effect direction" => "Dirección del efecto",
        "Light color (RGB effects)" => "Color de la luz (efectos RGB)",
        "Lights on or off" => "Prender o apagar las luces",
        "Choose custom light group 1, 2 or 3" => "Elegir el grupo de luces propio 1, 2 o 3",
        "Save the current effect in that group" => "Guardar el efecto actual en ese grupo",
        "Turn: volume. Press: mute" => "Girar: volumen. Apretar: silenciar",
        "Lock or unlock the Win key" => "Bloquear o desbloquear la tecla Win",
        "Print screen" => "Imprimir pantalla",
        "Pause" => "Pausa",
        "Scroll lock" => "Bloq Despl",
        "Insert" => "Insert",
        "Mac mode" => "Modo Mac",
        "Windows mode" => "Modo Windows",
        "Hold 3–5 s: factory reset" => "Mantener 3–5 s: restablecer de fábrica",
        "Settings menu: turn to move, press to confirm (Mac or Windows is under System)" => {
            "Menú de ajustes: girá para moverte, apretá para confirmar (Mac o Windows está en System)"
        }
        "Animation or main page" => "Animación o página principal",
        "Screen on or off" => "Prender o apagar la pantalla",
        "Bluetooth channel 1, 2 or 3. Hold 3 s: pair it" => "Canal Bluetooth 1, 2 o 3. Mantener 3 s: emparejar",
        "Hold 3 s: pair the 2.4 GHz receiver" => "Mantener 3 s: emparejar el receptor 2.4 GHz",
        "Media player" => "Reproductor multimedia",
        "Screen brightness −" => "Brillo de pantalla −",
        "Screen brightness +" => "Brillo de pantalla +",
        "Volume −" => "Volumen −",
        "Volume +" => "Volumen +",
        "Mission Control" => "Mission Control",
        "Mute" => "Silenciar",
        "Launchpad" => "Launchpad",
        "Stop" => "Detener",
        "Keyboard backlight −" => "Luz del teclado −",
        "Keyboard backlight +" => "Luz del teclado +",
        "Previous track" => "Pista anterior",
        "Next track" => "Pista siguiente",
        "Play/pause" => "Reproducir/pausar",
        "Mail" => "Correo",
        "Browser" => "Navegador",
        "This PC" => "Este equipo",
        "Calculator" => "Calculadora",

        // About
        "Configures the AJAZZ AK820 Pro and AK820 keyboards without the official software." => {
            "Configura los teclados AJAZZ AK820 Pro y AK820 sin el programa oficial."
        }
        "Version" => "Versión",
        "License" => "Licencia",
        "GitHub page" => "Página de GitHub",
        "Report a problem" => "Informar un problema",
        "Open an issue" => "Abrir un issue",
        "Could not open the link" => "No se pudo abrir el enlace",
        "Credits" => "Créditos",
        "AK820 (non-Pro) support: koloved" => "Soporte para la AK820 (no Pro): koloved",
        // Anchor of the credits section: there is no Spanish README.
        "#credits" => "#credits",
        "Protocol" => "Protocolo",
        "Reference projects in the README" => "Proyectos de referencia en el README",
        "Not affiliated with or endorsed by AJAZZ. AJAZZ and AK820 are trademarks of their respective owners." => {
            "Proyecto sin afiliación ni aval de AJAZZ. AJAZZ y AK820 son marcas de sus respectivos dueños."
        }

        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The string literal starting at `s` (after its opening quote), unescaped.
    fn literal(s: &str) -> String {
        let mut out = String::new();
        let mut chars = s.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => return out,
                '\\' => match chars.next() {
                    Some(c @ ('"' | '\\')) => out.push(c),
                    Some('n') => out.push('\n'),
                    other => panic!("escape not handled by this test: {other:?} after {out:?}"),
                },
                c => out.push(c),
            }
        }
        panic!("unterminated string: {out:?}");
    }

    /// First argument of every `t("…", …)` call in `source`.
    fn t_literals(source: &str) -> Vec<String> {
        source
            .match_indices("t(")
            .filter(|(i, _)| !source[..*i].ends_with(|c: char| c.is_alphanumeric() || c == '_'))
            .filter_map(|(i, _)| source[i + 2..].trim_start().strip_prefix('"').map(literal))
            .collect()
    }

    /// First string of every mode name pair in `mode_label`, which reaches `t()` through variables.
    fn mode_names(source: &str) -> Vec<String> {
        source
            .lines()
            .filter(|l| l.trim_start().starts_with("Mode::"))
            .filter_map(|l| l.split_once("=> (\""))
            .map(|(_, rest)| literal(rest))
            .collect()
    }

    #[test]
    fn finds_literals() {
        let source = "t(\"a\", \"b\") format!(\"x\") t(\n    \"say \\\"hi\\\"\",\n    \"c\") t(en, it)";
        assert_eq!(t_literals(source), ["a", "say \"hi\""]);
    }

    #[test]
    fn every_t_literal_is_translated() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/gui");
        let mut found = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            // This file only has the examples of the test above.
            if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("es.rs") {
                let source = std::fs::read_to_string(path).unwrap();
                found.extend(t_literals(&source));
                found.extend(mode_names(&source));
            }
        }
        assert!(found.len() > 300, "the scan found only {} texts", found.len());
        let missing: Vec<&String> = found.iter().filter(|en| lookup(en).is_none()).collect();
        assert!(missing.is_empty(), "no Spanish translation in es.rs for: {missing:#?}");
    }
}
