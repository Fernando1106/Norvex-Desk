# Norvex Desk

Escritorio remoto de la familia Norvex. Es una versión modificada de [RustDesk](https://github.com/rustdesk/rustdesk), de Purslane
Tech Pte. Ltd. y sus colaboradores. Parte de la versión 1.5.5.

**Licencia: AGPL-3.0**, distinta de la MIT de Norvex y Norvex Files. Se puede usar, modificar y también vender, pero quien reciba el
programa tiene que poder conseguir el código completo de esa misma versión, con la misma licencia. Por eso el repositorio es público,
y por eso no se puede copiar código de aquí a Norvex o Norvex Files sin que les afecte. [LICENCE](LICENCE) y los avisos de copyright
del original acompañan a cada copia.

## Qué cambia

Lo propio está en `src/norvex.rs`, `src/norvex/` y `flutter/lib/norvex/`; el resto del código solo lo consulta.

- **Nombre e identificadores propios** (`NorvexDesk.exe`, servicio `NorvexDesk`, carpetas, registro y enlaces `norvexdesk://`), para
  que pueda estar instalado a la vez que el original. El identificador va sin espacio porque el original construye órdenes con él.
- **Actualizaciones propias**: solo de `Fernando1106/Norvex-Desk` y firmadas con nuestra clave. Al buscarlas no se envía ningún dato
  del equipo (el original manda un identificador). Están apagadas en todo lo que se compila a mano.
- **Versión propia** (`norvex::VERSION`), que sale de la etiqueta. `crate::VERSION` sigue siendo la del original: es la que se dice al
  otro equipo para saber qué funciones tienen los dos.
- **Servidor**: los públicos de RustDesk. Para usar uno propio se rellenan `SERVER` y `SERVER_KEY` en `src/norvex.rs`.
- **Cuenta**: visible mientras se usen los servidores públicos, que rechazan la conexión de quien no ha iniciado sesión (solo el que
  controla). Es una cuenta de RustDesk y se entra con Google, GitHub o Microsoft. Con servidor propio se oculta sola. La libreta de
  direcciones, los dispositivos accesibles y las notas de una conexión siguen ocultos: `ADDRESS_BOOK` en `src/norvex.rs`.
- **Aspecto**: lo nuestro está en `flutter/lib/norvex/` (`style.dart` los colores que el tema no tiene, `home.dart` la ventana
  principal, `peers.dart` las pestañas y las tarjetas de equipos, `settings.dart` Ajustes, `toolbar.dart` la barra de una
  conexión); los colores base, en `MyTheme` (`flutter/lib/common.dart`). La
  letra es Rubik (`flutter/assets/Rubik-*.ttf`, licencia OFL).
- **Iniciar sesión**: si el servidor público rechaza la conexión por no tener cuenta, sale `flutter/lib/norvex/login_required.dart` en
  vez de su texto en inglés. Lo reconoce por las palabras «log in»: si las cambian, volverá a verse el suyo.
- **Iniciar con Windows** (`src/norvex/autostart.rs`): con el interruptor quitado, el servicio queda en arranque manual. Lo inicia el
  programa al abrirse (al quitarlo se da permiso para ello a quien use el equipo) y se para solo unos segundos después de cerrarlo.
- **Buscar actualizaciones**: el botón de *Ajustes > Acerca de* es `flutter/lib/norvex/update_button.dart`.
- **Actualizar**: el cuadro de descarga es `flutter/lib/norvex/update.dart`. Mientras se instala sale la misma ventana animada que en
  Norvex y Norvex Files (`src/norvex/update_splash.rs`), solo si alguien ha pulsado «Actualizar»: las automáticas son silenciosas. Sus
  partes fijas salen de `python tools/norvex/make_splash.py`, que hay que repetir si cambia el logo.
- **Fondo de pantalla en Recientes** (`src/norvex/wallpaper.rs`): quien se conecta lo pide y el otro equipo, si es un Norvex Desk en
  Windows y su dueño no lo ha desactivado en Ajustes, contesta con una copia pequeña. Se guarda en la carpeta `norvex-wallpapers` de
  la configuración y se borra al quitar el equipo de la lista. Los dos mensajes son los campos 1000 y 1001 de `Misc`
  (`libs/base/protos/message.proto`), lejos de los del original para que no choquen.

Es compatible con RustDesk: desde uno se puede entrar en el otro.

**Logo:** el original es `res/icon.png`; los demás tamaños salen de él con `python tools/norvex/make_icons.py`, que también acepta una
imagen nueva. Solo cubre Windows: los iconos de Mac, Linux y móvil siguen siendo los de RustDesk, que es una marca suya, y habría que
cambiarlos antes de publicar para esos sistemas.

## Primera vez

1. En GitHub, crear el repositorio `Fernando1106/Norvex-Desk`, **público** y vacío. Si es privado, las copias instaladas no pueden leer
   las versiones. Si cambia el nombre, hay que cambiarlo también en `src/norvex.rs` (`RELEASES`); si no coinciden, la publicación se
   detiene.
2. Crear la clave que firma las actualizaciones:

   ```powershell
   python -m pip install cryptography
   python tools/norvex/make_key.py
   ```

   La parte pública queda en `src/update_metadata.rs`, que hay que incluir en un commit. La privada queda en tu carpeta de usuario,
   fuera del proyecto. **Haz una copia de seguridad**: si se pierde, las copias instaladas no podrán actualizarse; si se filtra, quien
   la tenga podría instalar lo que quiera en esos equipos.
3. En el repositorio, *Settings > Secrets and variables > Actions > New repository secret*: nombre `NORVEX_UPDATE_KEY`, valor el
   contenido de ese archivo.
4. Subir la rama:

   ```powershell
   git push -u origin norvex
   ```

## Publicar una versión

Lo hace GitHub con `.github/workflows/norvex-release.yml`.

**No uses nunca `git push --tags`**: las etiquetas `1.5.5` y similares son del original. Las nuestras empiezan por `norvex-`.

1. **Ensayo, sin publicar nada:** en GitHub, *Actions > Norvex Desk release > Run workflow*. Al terminar deja el programa como descarga
   de esa ejecución, para probarlo. Si se le cambia el nombre a `NorvexDesk-install.exe`, se abre directamente en la instalación.
2. **Publicar:** subir una etiqueta con el número de versión. No hay que cambiar ningún archivo.

   ```powershell
   git tag norvex-1.5.6
   git push origin norvex-1.5.6
   ```

Cada versión debe tener un número mayor que la anterior, o la publicación se detiene. No hay betas: una etiqueta con guion en el número
(`norvex-1.5.6-beta.1`) se rechaza.

Las copias **instaladas** la reciben solas: miran al poco de arrancar y después cada dos horas, y se instala cuando no hay ninguna
conexión abierta. Se puede apagar en Ajustes. Las portables solo avisan. **No repartas un programa compilado a mano: no se
actualizaría nunca.**

Las librerías de vídeo y sonido se guardan compiladas en la caché de GitHub, porque casi nunca cambian. De eso se encarga
`.github/workflows/norvex-libraries.yml` (*Norvex Desk libraries*), que se lanza solo: al subir a `norvex` un cambio que las afecte y
cada cuatro días, porque GitHub borra lo que no se usa en siete. Si no están guardadas, la publicación las compila y tarda más, pero
sale igual. Los tests van en otra máquina a la vez que la compilación; si falla cualquiera de las dos, no se publica nada.

El texto con los enlaces de descarga que sale en cada versión está en `.github/release-notes.md`. Los instaladores no llevan firma
digital y Windows avisa de "editor desconocido".

## Compilar a mano

Hacen falta las Build Tools de Visual Studio, Rust 1.75, Flutter 3.24.5, LLVM 15.0.6, vcpkg y el generador `flutter_rust_bridge_codegen`
1.80.1: las versiones exactas y los pasos son los de `norvex-release.yml`, `norvex-libraries.yml` y `bridge.yml`, en `.github/workflows`. Flutter necesita además el
*Modo de desarrollador* de Windows (Configuración > Sistema > Para programadores).

## Traer mejoras del original

El remoto `upstream` es el original y tiene la subida desactivada.

```powershell
git fetch upstream --tags
git merge 1.5.6        # la versión que se quiera
git submodule update --init --recursive
python tools/norvex/after_merge.py
```

`after_merge.py` quita las automatizaciones del original para su propio GitHub (si Git avisa de un conflicto en alguna, basta con
borrarla) y dice qué hay que revisar a mano: herramientas que han cambiado de versión y sitios donde se haya perdido un cambio nuestro.
Después hay que pasar un ensayo de la publicación.
