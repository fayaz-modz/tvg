import re
with open("examples/demo.svg") as f:
    text = f.read()

print("Occurrences of <g transform:")
for match in re.findall(r'<g transform="[^"]*">', text):
    print(match)
