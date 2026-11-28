+++
covenant = 1
id = "fixture.clamp"
target = "python:fixtures.math:clamp"
witness = "python:fixtures.reference:clamp"
tier = "T2"
+++

# clamp

Clamp `v` into `[lo, hi]`. Fenced blocks with other info strings are prose:

```python
# an illustration, not a contract block
clamp(5, 0, 3) == 3
```

    indented code is prose too

```signature
clamp(v: int, lo: int, hi: int) -> int
```

~~~requires
lo <= hi
~~~

```ensures in_range
lo <= result <= hi
```

~~~ensures identity_inside
not (lo <= v <= hi) or result == v
~~~

~~~raises TypeError wrong_type
not isinstance(v, int)
~~~

~~~modifies
nothing
~~~

~~~generate v
st.integers(-100, 100)
~~~

~~~generate lo
st.integers(-100, 0)
~~~

~~~generate hi
st.integers(0, 100)
~~~

~~~helpers
import math

def between(a, b, c):
    return a <= b <= c
~~~
