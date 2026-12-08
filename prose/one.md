# [Day 1: Dusty Shed](https://adventofcode.com/2026/day/1)

## Part One: Puzzle
> See the official site for the full problem description

In short, we are given a list of numbers and told that we need to find the **three most common** elements.

```rust $rawSample
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
```

In this list, the three most common are `76`, `57`, and `43`.
The puzzle answer is the result of multiplying them together, for `186276` for the example.

## Part One: Solution
First we need to inject the raw sample into a string so we can use it.
```rust $sample
const SAMPLE: &str = "\
@{rawSample}
";
```
> [!NOTE]
> Current `mdlit` limitations on how other blocks can be referenced mean there is a trailing newline that will need to be stripped/ignored during processing.

Let's also write a sanity test just to prove this all works:
```rust ${test sample loading}
#[test]
fn test_sample_loading() {
    assert_eq!(&SAMPLE[0..4], "57\n5");
    assert_eq!(&SAMPLE[SAMPLE.len()-4..], "\n76\n");
}
```

Anyway, the actual solution for part one is quite simple if we just

```rust $itertools
use itertools::Itertools;
```

Specifically the functionality we want is the [k_largest_by](https://docs.rs/itertools/latest/itertools/trait.Itertools.html#method.k_largest_by) function, docs reproduced here:

> ```rust
> fn k_largest_by<F>(self, k: usize, cmp: F) -> IntoIter<Self::Item>
> where
>     Self: Sized,
>     F: FnMut(&Self::Item, &Self::Item) -> Ordering,
> ```
> > Sort the k largest elements into a new iterator using the provided comparison.
> >
> > The sorted iterator, if directly collected to a `Vec`, is converted without any extra copying or allocation cost.
> >
> > Functionally equivalent to [k_smallest_by](https://docs.rs/itertools/latest/itertools/trait.Itertools.html#method.k_smallest_by) with a reversed `Ord`.
>
> ```rust
> use itertools::Itertools;
>
> // A random permutation of 0..15
> let numbers = vec![6, 9, 1, 14, 0, 4, 8, 7, 11, 2, 10, 3, 13, 12, 5];
>
> let five_largest = numbers
>     .into_iter()
>     .k_largest_by(5, |a, b| (a % 7).cmp(&(b % 7)).then(a.cmp(b)));
>
> itertools::assert_equal(five_largest, vec![13, 6, 12, 5, 11]);
> ```

Nice. So what we need to do is:
1. Parse the input into integers
    ```rust ${parse and count}
    input
        .split_whitespace()
        .map_while(|c| c.parse::<u32>().ok())
    ```
1. Calculate the [counts](https://docs.rs/itertools/latest/itertools/trait.Itertools.html#method.counts) of each ID, again thanks to Itertools
    ```rust ${parse and count}+
    .counts()
    // `counts` returns a `HashMap` but we want to keep chaining
    .iter()
    ```
1. Find the 3 largest counts in that collection
    ```rust $largest
    .k_largest_by(3, |(_anum, acount), (_bnum, bcount)| acount.cmp(bcount))
    ```
1. Discard the values (counts) since we just need the keys (input IDs)
    ```rust ${map reduce}
    .map(|(num, _count)| *num)
    ```
1. And finally, multiply them all together
    ```rust ${map reduce}+
    .reduce(std::ops::Mul::mul)
    ```

Now all we have to do is wire the input into the solver iterator chain

```rust ${three largest}
pub(crate) fn solve_pt1(input: &str) -> Option<u32> {
    @{parse and count}
    // This being broken out will make sense shortly
    @{largest}
    @{map reduce}
}
```

Then pop it in a test against the sample input

```rust $test_pt1
#[test]
fn pt1() {
    assert_eq!(Some(186276), solve_pt1(SAMPLE))
}
```

## Part Two: Puzzle
Part two reverses the question and asks for the product of the three **least** common elements in the list.
For the example, those are `45`, `78`, and `55` which multiply to `193050`.

# Part Two: Solution
There are of course many ways to solve this, but since we wrote it modularly *and* we have the power of codegen (*and* I wrote this doc after having solved both parts), we can do this in a couple lines by swapping out one of the elements in the iterator chain:

```rust ${three smallest}
pub(crate) fn solve_pt2(input: &str) -> Option<u32> {
    @{parse and count}
    .k_smallest_by(3, |(_anum, acount), (_bnum, bcount)| acount.cmp(bcount))
    @{map reduce}
}
```

Might as well also validate this works with another test

```rust $test_pt2
#[test]
fn pt2() {
    assert_eq!(Some(193050), solve_pt2(SAMPLE))
}
```

## Final module construction
```rust $[*]
@{itertools}

@{three largest}
@{three smallest}

#[cfg(test)]
mod test {
    use super::*;

// avoid leading space with the string literal
@{sample}
    @{test sample loading}
    @{test_pt1}
    @{test_pt2}
}
```
