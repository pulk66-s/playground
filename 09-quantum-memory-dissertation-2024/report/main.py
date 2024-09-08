file = "report.md"
content = ""

with open(file, "r") as f:
    content = f.read()

print(content)

word_count = len(content.split())
print(word_count)