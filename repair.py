s = open('fix.py', encoding='utf-8').read().replace("\\'\\'\\'", "'''")
head, sep, tail = s.partition("f = 'src/commands/meta/ai.txt'")
assert sep
tail = tail.replace('\\\\n', '\\n')
open('fix.py', 'w', encoding='utf-8').write(head + sep + tail)
