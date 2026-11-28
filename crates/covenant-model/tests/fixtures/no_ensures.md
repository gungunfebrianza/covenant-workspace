+++
covenant = 1
id = "fixture.absolute"
target = "python:fixtures.math:absolute"
witness = "python:fixtures.reference:absolute"
+++

~~~signature
absolute(n: int) -> int
~~~

~~~modifies
nothing
~~~

~~~generate n
st.integers()
~~~
