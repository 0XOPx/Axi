# Axi GUIlib

Axi GUIlib is the planned standard GUI library for building Windows desktop applications with Axi.

## Goals

- Support both the Axi interpreter (`axi run`) and native MSVC builds (`axi build`).
- Use Win32 for native window management, standard controls, menus, and dialogs.
- Provide a custom-drawing layer for application surfaces, colors, borders, and other visual elements.
- Keep the public API identical between interpreter and native execution.
- Avoid requiring users to write C++ or call Win32 APIs directly.

## Public API

The initial API is intentionally small:

```axi
!import <guilib.al>

fn main() {
    let app = gui_window("My Axi App", 800, 500)
    let heading = gui_label(app, "Hello from Axi!", 24, 24)
    let button = gui_button(app, "Click me", 24, 72, 160, 40)
    gui_on_click(button, "on_click")
    gui_show(app)
    gui_run(app)
}

fn on_click() {
    gui_message("Hello!", "Axi GUIlib")
}
```

The API above is the proposed first release surface. It is not yet a runnable example until the interpreter and C++ runtime implementations land.

## Initial functions

| Function | Purpose |
| --- | --- |
| `gui_window(title, width, height)` | Create a top-level window and return its handle |
| `gui_label(window, text, x, y)` | Add a text label |
| `gui_button(window, text, x, y, width, height)` | Add a clickable button |
| `gui_on_click(control, function_name)` | Bind a named Axi function to a control event |
| `gui_show(window)` | Show the window |
| `gui_run(window)` | Run the window message loop |
| `gui_message(text, title)` | Display a native message dialog |

## Backend architecture

GUIlib has two runtime adapters with one shared API:

1. **Interpreter adapter:** Axi built-ins call the Windows GUI runtime directly. Event dispatch invokes the named Axi function in the running VM.
2. **Native adapter:** The C++ source generator emits calls to the matching C++ GUI runtime. MSVC links the required Windows system libraries.

The native window uses Win32 window management and standard controls. Custom drawing is layered onto the window for surfaces and styling that should not be limited to the operating system's standard control appearance.

## Implementation milestones

1. Define and stabilize the public API and handle model.
2. Implement window creation, labels, buttons, dialogs, and event dispatch in the interpreter.
3. Implement the same functions in generated C++ and link the Win32 libraries.
4. Add project examples and automated syntax/backend tests.
5. Add text inputs, menus, layout helpers, and additional drawing primitives.

## Compatibility

The first implementation targets Windows. The public API should remain backend-neutral so that future platform adapters can be added without changing Axi application code.
