+++
covenant = 1
id = "sorted.insert_sorted"
target = "python:examples.seed.sorted_list:insert_sorted"
witness = "python:examples.seed.reference:insert_sorted"
tier = "T1"
+++

# insert_sorted

Insert `x` into an already sorted list and return a new sorted list.

~~~signature
insert_sorted(xs: list[int], x: int) -> list[int]
~~~

~~~requires
is_sorted(xs)
~~~

~~~ensures sorted
is_sorted(result)
~~~

~~~ensures permutation
Counter(result) == Counter(xs) + Counter([x])
~~~

~~~modifies
nothing
~~~

~~~generate xs
st.lists(st.integers(-50, 50), max_size=20).map(sorted)
~~~

~~~generate x
st.integers(-50, 50)
~~~

~~~helpers
from collections import Counter
def is_sorted(v): return all(a <= b for a, b in zip(v, v[1:]))
~~~
