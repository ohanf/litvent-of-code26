render DAY:
  pandoc --from gfm --to html --standalone prose/{{DAY}}.md -o target/{{DAY}}.html

test DAY:
  cargo test literate::{{DAY}}
