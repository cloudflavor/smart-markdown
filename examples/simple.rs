use smart_markdown::Markdown;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut md = Markdown::parse(MARKDOWN);
    md.render();

    Ok(())
}

const MARKDOWN: &str = r##"
# Smart Markdown Render

A rust crate that **renders markdown** to the terminal with *full* inline formatting support.

## Features

- Headings with setext underline style
- **Bold**, *italic*, ~~strikethrough~~, and `inline code`
- [Links](https://example.com) rendered with underline
- Lists and blockquotes

### Table Support

| name  | age | description                               |
|-------|-----|-------------------------------------------|
| Alice | 30  | senior engineer                           |
| Bob   | 25  | junior dev who writes very long descriptions that span multiple lines |
| Carol | 28  | product manager                           |

> This is a blockquote that demonstrates the dimmed gutter style.
> It wraps text to fit the terminal width.

---

### Ordered List

1. First item with **bold text**
2. Second item with `code`
3. Third item

### Unordered List

- Simple item
- Item with ~~strikethrough~~
- Another item

### Code Blocks

```rust
/// A simple struct with fields
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn distance(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}
```

```python
def fibonacci(n: int) -> list[int]:
    """Return the first n Fibonacci numbers."""
    a, b = 0, 1
    result = []
    for _ in range(n):
        result.append(a)
        a, b = b, a + b
    return result

print(fibonacci(10))
```

```go
package main

import "fmt"

func main() {
    greet := "Hello, 世界"
    fmt.Println(greet)
}
```

"##;
