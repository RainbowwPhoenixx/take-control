# Game input handling

Notes about how the game handles input

## Mapping of window messages to what the game uses them for

This list was constructed by blocking the given window message and observing what happens in game

- WM_INPUT: used only for mouse movement in-game. Blocking this does not impact menu movement with the mouse, or shooting the gun
- WM_MOUSEMOVE: used only to track hovering elements in menus. Buttons stop highlighting, but clicking on them still works. In-game clicking still works
- WM_LBUTTONDOWN and variants: blocking this prevents clicking in menus. shooting in-game is unaffected
- WM_LBUTTONUP and variants: blocking this completely prevents clicking in menus. shooting in-game is unaffected

## Workings

For nearly all inputs, the game processes them through the window procedures and queues them up into a LocklessFifo. That queue is emptied by InputManager later, who uses it to update its internal state of pressed keys, and dispatch events for UI purposes.

The only exception to this is the mouse buttons state, which is not computed from the window messages, but is polled during InputManager::update (more specifically, InputX86::update) using GetAsyncKeyState. This same update function is used to transition other key states from clicked to pressed.

The game loop then polls InputManager's internal state to figure out which key is clicked/down and which actions to perform in-game.

TLDR:
- menus consume events that initially come from window messages
- the game consumes events that initally come from:
    - window messages for keyboard and mouse movement
    - polling for clicks