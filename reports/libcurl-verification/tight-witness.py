"""Generate a ground SMT query for one derivation of the 9-to-1 control."""
from pathlib import Path
import re
import sys

source = Path(sys.argv[1]).read_text()
stack = [[]]
for token in re.findall(r'\(|\)|[^()\s]+', re.sub(r';[^\n]*', '', source)):
    if token == '(':
        stack.append([])
    elif token == ')':
        item = stack.pop()
        stack[-1].append(item)
    else:
        stack[-1].append(token)
forms = stack[0]
rules = [item[1] for item in forms if item[0] == 'rule']
sorts = {item[1]: item[2] for item in forms if item[0] == 'declare-var'}
relations = {item[1] for item in forms if item[0] == 'declare-rel'}

def fmt(term):
    return '(' + ' '.join(map(fmt, term)) + ')' if isinstance(term, list) else term

def emit(term):
    print(fmt(term))

def expand(term, env):
    if isinstance(term, str):
        return env.get(term, term)
    if term[0] == 'let':
        bindings = {k: expand(v, env) for k, v in term[1]}
        return expand(term[2], dict(env, **bindings))
    return [expand(v, env) for v in term]

def atom(term):
    return term if isinstance(term, list) else [term]

emit(['set-logic', 'ALL'])
instance_count = 0

def step(rule, *witnesses, byte=None):
    global instance_count
    instance_count += 1
    used = set(re.findall(r'[^()\s]+', fmt(rules[rule]))) & sorts.keys()
    env = {v: f'v{instance_count}_{v}' for v in sorted(used)}
    for v, name in env.items():
        emit(['declare-const', name, sorts[v]])
    term = expand(rules[rule], env)
    if isinstance(term, list) and term[0] == '=>':
        premise, head = term[1:]
        clauses = premise[1:] if isinstance(premise, list) and premise[0] == 'and' else [premise]
    else:
        clauses, head = [], term
    inputs = []
    for clause in clauses:
        if atom(clause)[0] in relations:
            inputs.append(atom(clause))
        else:
            emit(['assert', clause])
    assert len(inputs) == len(witnesses), rule
    for target, witness in zip(inputs, witnesses):
        assert target[0] == witness[0] and len(target) == len(witness), rule
        for arg, value in zip(target[1:], witness[1:]):
            emit(['assert', ['=', arg, value]])
    if byte is not None:
        emit(['assert', ['=', env['main@%call3.i_0'], str(byte)]])
    return atom(head)

def decode_hex_triplets(count):
    node = step(7)
    for rule in [8, 11, 14, 16]:
        node = step(rule, node)
    for i in range(count):
        for rule in [17, 19, 27, 35, 36 if i + 1 == count else 37]:
            node = step(rule, node)
    for rule in [38, 40, 42, 43, 45, 47, 48]:
        node = step(rule, node)
    return node

node = step(52, step(50, step(49)))
payload = b'%25%34%31'
for i, byte in enumerate(payload):
    node = step(54 if i + 1 == len(payload) else 55, node, byte=byte)
node = step(53, node, decode_hex_triplets(3))
node = step(56, node, decode_hex_triplets(1))
node = step(59, step(58, step(57, node)))
query = next(item[1] for item in forms if item[0] == 'query')
assert node == [query]
emit(['check-sat'])
