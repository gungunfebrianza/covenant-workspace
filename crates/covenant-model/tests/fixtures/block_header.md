+++
covenant = 1
id = "fixture.absolute"
target = "python:fixtures.math:absolute"
witness = "python:fixtures.reference:absolute"
+++

~~~signature
absolute(n: int) -> int
~~~

~~~requires extra
n > 0
~~~

~~~ensures non_negative
result >= 0
~~~

~~~modifies
nothing
~~~

~~~generate n
st.integers()
~~~
