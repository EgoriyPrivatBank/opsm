## ADDED Requirements

### Requirement: Sidebar Side Applies To Every Screen

Все экраны с боковой панелью SHALL учитывать `layout.sidebar = "left" | "right"` из темы, включая «Избранное» и экран плейлиста. Боковая панель SHALL занимать выбранную сторону, а содержимое экрана — противоположную.

#### Scenario: Right sidebar on favorites

- **WHEN** тема задаёт `sidebar = "right"`, пользователь открывает «Избранное»
- **THEN** боковая панель отображается справа, а список избранного — слева

#### Scenario: Right sidebar on a playlist

- **WHEN** тема задаёт `sidebar = "right"`, пользователь открывает плейлист
- **THEN** боковая панель отображается справа, а список плейлиста — слева
