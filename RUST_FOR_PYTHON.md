# 🦀 Rust для Python-разработчиков

Этот файл объясняет ключевые концепции Rust, которые используются в нашем блокчейне, для тех, кто знает только Python.

---

## 🔑 1. `mut` - Изменяемость (Mutability)

### В Python:
```python
x = 10
x = 20  # Всегда можно изменить
x += 5  # Всегда можно изменить
```

### В Rust:
```rust
let x = 10;      // НЕИЗМЕНЯЕМАЯ переменная
x = 20;          // ❌ ОШИБКА! Нельзя изменить

let mut x = 10;  // ИЗМЕНЯЕМАЯ переменная (mut = mutable)
x = 20;          // ✅ ОК! Можно изменить
x += 5;          // ✅ ОК! Можно изменить
```

**Почему это важно?**
- Rust по умолчанию делает переменные неизменяемыми (безопаснее)
- Если нужно изменить - явно указываем `mut`
- Это помогает избежать случайных изменений

**В нашем коде:**
```rust
let mut block = Block { ... };  // Можем изменять block
block.nonce += 1;               // Изменяем nonce
block.hash = block.calculate_hash(); // Изменяем hash
```

---

## 📦 2. `struct` - Структуры (Классы в Python)

### В Python:
```python
class Block:
    def __init__(self, data, previous_hash):
        self.data = data
        self.previous_hash = previous_hash
        self.hash = ""
```

### В Rust:
```rust
struct Block {
    data: String,
    previous_hash: String,
    hash: String,
}
```

**Разница:**
- В Python классы могут иметь методы внутри
- В Rust структуры только хранят данные
- Методы пишутся отдельно в блоке `impl` (см. ниже)

---

## 🛠️ 3. `impl` - Реализация методов

### В Python:
```python
class Block:
    def calculate_hash(self):
        return "some_hash"
```

### В Rust:
```rust
struct Block { ... }

impl Block {  // Реализуем методы для Block
    fn calculate_hash(&self) -> String {
        return "some_hash".to_string();
    }
}
```

**Объяснение:**
- `impl Block` = "реализуем методы для структуры Block"
- Аналог методов класса в Python

---

## 👁️ 4. `&self` и `&mut self` - Ссылки на себя

### В Python:
```python
def calculate_hash(self):        # self - ссылка на объект
    return self.data + self.hash
```

### В Rust:
```rust
// &self - только читаем данные (не изменяем)
fn calculate_hash(&self) -> String {
    return self.data.clone() + &self.hash;
}

// &mut self - можем изменять данные
fn mine_block(&mut self, difficulty: usize) {
    self.nonce += 1;  // Изменяем self
    self.hash = self.calculate_hash();
}
```

**Типы ссылок:**
- `&self` - только чтение (как `self` в Python, но без изменений)
- `&mut self` - чтение и изменение (как `self` в Python с изменением)
- `self` - владение (редко используется, передает владение)

**В нашем коде:**
```rust
fn calculate_hash(&self) -> String { ... }  // Только читаем
fn mine_block(&mut self, ...) { ... }      // Изменяем nonce и hash
```

---

## 📚 5. `Vec` - Вектор (Список в Python)

### В Python:
```python
chain = []  # Список
chain.append(block)
block = chain[0]
```

### В Rust:
```rust
let mut chain: Vec<Block> = Vec::new();  // Вектор блоков
chain.push(block);                       // Добавляем элемент
let block = &chain[0];                   // Получаем элемент
```

**Разница:**
- `Vec` - это динамический массив (как список в Python)
- Нужно указывать тип: `Vec<Block>` = "вектор из Block"
- `push()` вместо `append()`

**В нашем коде:**
```rust
chain: Vec<Block>,           // Вектор блоков
self.chain.push(genesis);    // Добавляем блок
```

---

## 🔤 6. `String` vs `&str` - Строки

### В Python:
```python
s = "Hello"  # Всегда строка, можно изменять
```

### В Rust:
```rust
let s: &str = "Hello";        // Строковый срез (неизменяемый)
let s: String = "Hello".to_string();  // Собственная строка (изменяемая)
```

**Разница:**
- `&str` - ссылка на строку (как `str` в Python, но неизменяемый)
- `String` - владеющая строка (можно изменять, как список в Python)

**В нашем коде:**
```rust
data: String,                              // Владеющая строка
"Генезис блок...".to_string()             // Преобразуем &str в String
```

---

## 📝 7. `let` - Объявление переменных

### В Python:
```python
x = 10
name = "Alice"
```

### В Rust:
```rust
let x = 10;                    // Тип выводится автоматически
let name: String = "Alice".to_string();  // Явно указываем тип
let mut counter = 0;           // Изменяемая переменная
```

**Разница:**
- `let` - объявление переменной (как `=` в Python)
- Тип можно указать явно или Rust выведет сам
- По умолчанию переменные неизменяемые (нужен `mut`)

---

## ➡️ 8. `->` - Возвращаемый тип

### В Python:
```python
def calculate_hash(self) -> str:  # Возвращает str
    return "hash"
```

### В Rust:
```rust
fn calculate_hash(&self) -> String {  # Возвращает String
    return "hash".to_string();
}
```

**Объяснение:**
- `-> String` = "функция возвращает String"
- Аналог `-> str` в Python (type hints)

---

## 🏷️ 9. `#[derive(...)]` - Атрибуты

### В Python:
```python
# Нет прямого аналога
```

### В Rust:
```rust
#[derive(Debug, Clone)]
struct Block { ... }
```

**Объяснение:**
- `#[derive(...)]` - автоматически генерирует код
- `Debug` - позволяет выводить структуру через `println!("{:?}", block)`
- `Clone` - позволяет клонировать структуру через `.clone()`

**В нашем коде:**
```rust
#[derive(Debug, Clone)]  // Можем клонировать и выводить Block
struct Block { ... }
```

---

## 📥 10. `use` - Импорты

### В Python:
```python
import sha2
from sha2 import Sha256
```

### В Rust:
```rust
use sha2::{Sha256, Digest};  // Импортируем Sha256 и Digest
use chrono::Utc;              // Импортируем Utc
```

**Разница:**
- `use` - импорт модулей/типов
- `{Sha256, Digest}` - импорт нескольких типов из одного модуля

---

## 🔢 11. Типы чисел

### В Python:
```python
x = 10        # int (неограниченный размер)
y = 3.14      # float
```

### В Rust:
```rust
let x: i32 = 10;      // 32-битное целое со знаком (-2^31 до 2^31-1)
let x: i64 = 10;      // 64-битное целое со знаком
let x: u64 = 10;      // 64-битное целое БЕЗ знака (только положительные)
let x: usize = 10;    // Размер указателя (для индексов массивов)
```

**Типы в нашем коде:**
```rust
timestamp: i64,    // Время (64-битное целое со знаком)
nonce: u64,        // Nonce (64-битное целое без знака)
difficulty: usize, // Сложность (для индексов)
```

---

## 🔗 12. `&` - Ссылки (References)

### В Python:
```python
x = [1, 2, 3]
y = x  # y ссылается на тот же список
```

### В Rust:
```rust
let x = vec![1, 2, 3];
let y = &x;  // y - ссылка на x (не владеет данными)
```

**Объяснение:**
- `&` - создает ссылку (не владеет данными)
- Позволяет читать данные без копирования
- В Python все переменные - ссылки по умолчанию
- В Rust нужно явно указывать `&` для ссылок

**В нашем коде:**
```rust
let current_block = &self.chain[i];  // Ссылка на блок (не копируем)
```

---

## 📋 13. `.clone()` - Клонирование

### В Python:
```python
x = [1, 2, 3]
y = x.copy()  # или y = x[:]
```

### В Rust:
```rust
let x = vec![1, 2, 3];
let y = x.clone();  // Создаем полную копию
```

**Объяснение:**
- В Rust по умолчанию данные не копируются (move semantics)
- `.clone()` - явно создает копию
- Нужно для структур с `#[derive(Clone)]`

**В нашем коде:**
```rust
let previous_hash = self.get_latest_block().hash.clone();  // Копируем хеш
```

---

## 🔄 14. `.to_string()` - Преобразование в строку

### В Python:
```python
x = 10
s = str(x)  # или s = "Hello"
```

### В Rust:
```rust
let x = 10;
let s = x.to_string();  // Преобразуем число в String
let s = "Hello".to_string();  // Преобразуем &str в String
```

**Объяснение:**
- `.to_string()` - преобразует в `String`
- Нужно для преобразования `&str` в `String` (когда нужна владеющая строка)

**В нашем коде:**
```rust
"Генезис блок...".to_string()  // Преобразуем строковый литерал в String
```

---

## 🎯 15. Примеры из нашего кода

### Пример 1: Создание блока
```rust
// Python эквивалент:
// block = Block("data", "prev_hash")

let mut block = Block::new(
    "data".to_string(),      // String вместо &str
    "prev_hash".to_string()
);
// mut - потому что будем изменять block при майнинге
```

### Пример 2: Майнинг
```rust
// Python эквивалент:
// def mine_block(self, difficulty):
//     self.nonce += 1

fn mine_block(&mut self, difficulty: usize) {
    // &mut self - можем изменять self
    self.nonce += 1;  // Изменяем nonce
    self.hash = self.calculate_hash();  // Изменяем hash
}
```

### Пример 3: Итерация
```rust
// Python эквивалент:
// for i, block in enumerate(chain):
//     print(block.data)

for (i, block) in self.chain.iter().enumerate() {
    // iter() - итератор (как for в Python)
    // enumerate() - добавляет индекс (как enumerate() в Python)
    println!("{}: {}", i, block.data);
}
```

---

## 📊 Сравнительная таблица

| Python | Rust | Объяснение |
|--------|------|------------|
| `x = 10` | `let x = 10` | Объявление переменной |
| `x = 20` | `let mut x = 20` | Изменяемая переменная |
| `class Block:` | `struct Block { ... }` | Структура данных |
| `def method(self):` | `fn method(&self) { ... }` | Метод (только чтение) |
| `def method(self): self.x += 1` | `fn method(&mut self) { self.x += 1 }` | Метод (изменение) |
| `list` | `Vec<T>` | Динамический массив |
| `str` | `&str` или `String` | Строка |
| `import module` | `use module` | Импорт |
| `-> str` | `-> String` | Возвращаемый тип |
| `x.copy()` | `x.clone()` | Клонирование |
| `str(x)` | `x.to_string()` | Преобразование в строку |

---

## 🎓 Ключевые отличия Rust от Python

1. **Изменяемость**: В Rust по умолчанию все неизменяемо (нужен `mut`)
2. **Типы**: Rust требует явных типов (или выводит их)
3. **Владение**: Rust следит за владением данными (ownership)
4. **Ссылки**: Нужно явно указывать `&` для ссылок
5. **Безопасность**: Rust проверяет все на этапе компиляции
6. **Производительность**: Rust компилируется в нативный код (быстрее Python)

---

## 💡 Советы для Python-разработчиков

1. **Всегда думайте об `mut`**: Если изменяете переменную - нужен `mut`
2. **Используйте ссылки `&`**: Для чтения данных без копирования
3. **Клонируйте явно**: Используйте `.clone()` когда нужно скопировать
4. **Преобразуйте строки**: Используйте `.to_string()` для `&str` → `String`
5. **Читайте ошибки компилятора**: Rust подсказывает, что не так!

---

**Удачи в изучении Rust! 🦀**


