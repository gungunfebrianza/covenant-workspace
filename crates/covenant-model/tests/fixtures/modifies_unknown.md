+++
covenant = 1
id = "fixture.absolute"
target = "python:fixtures.math:absolute"
witness = "python:fixtures.reference:absolute"
+++

~~~signature
absolute(n: int) -> int
~~~

~~~ensures non_negative
result >= 0
~~~

~~~modifies
n, m
~~~

~~~generate n
st.integers()
~~~
