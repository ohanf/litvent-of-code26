# Day 1: Dusty Shed

## Part One: Puzzle
"So, you know how we've been having such bad weather?" The Elf's hat is almost blown off her head as she leads you further into the outskirts of the North Pole complex. "The planes haven't been able to fly for a while, which means we're getting quite low on supplies. If we don't get new parts soon, we won't have time to make all the **presents for Christmas**!"

She leads you around a corner and toward a building you've never been inside. "Of course, we haven't always used planes." You almost trip over a long piece of metal as she slowly pushes open a rusty door on the side of the building. It takes your vision a few moments to adjust to the darkness; at first, all you can make out is dust and cobwebs.

"That brings us to our backup plan." You finally manage to resolve the large machine in the middle of the room: it's a giant Christmas train! Elves are hurriedly cleaning, organizing, loading, and otherwise preparing the train for immediate departure.

The Elf carefully leads you through the chaos. "There's an old rail network that reaches enough of the important facilities near here to get us what we need, if you're quick." Clearly, the Elves have already decided that you will be going on this mission.

To save Christmas, the Elves need **you** to **return with the supplies they need by December 12th.**

Collect stars by solving puzzles. Two puzzles will be made available on each day; the second puzzle is unlocked when you complete the first. Each puzzle grants one star. Good luck!

There are **only six more types of things** that the Elves need to find and load on the train before it can depart. All of the crates, tanks, boxes, and bins are labeled with the ID number of the type of thing they contain; the Elves have even found **a list of each container's ID number** (your puzzle input) for you to reference.

Unfortunately, although there was clearly a careful inventory management system at work here once, those records seem to have been lost, and so nobody remembers what each ID actually means.

You approach a group of Elves searching for the **contraptions, gizmos, and apparatuses.** They have had no luck searching through the hundreds of crates, but one of the Elves seems to recall that they used to have a lot of apparatuses and gizmos and contraptions.

Maybe there's a faster way to find what they're looking for: identify the three most common IDs in the list. For example:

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

In this list, the three most common IDs are `76`, `57`, and `43`. Surely, these are the IDs for the gizmos, contraptions, and apparatuses! (Multiplying these IDs together gives `186276`.)

Analyze your list of IDs. **What do you get if you multiply together the three IDs which appear most often?**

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
That worked perfectly! The Elves quickly locate all the contraptions, apparatuses, and gizmos they need.

While they're loaded onto the train, you go to help the Elves looking for the remaining three types of things they need: **thingamabobs, thingamajigs, and screws.** One of the Elves vaguely recalls her grandfather complaining about how he had to walk all the way across the shed every time he needed a thingamajig, thingamabob, or a screw, since there were always so few containers of each.

This time, you'll need to identify the **three least common** IDs in the list. In the example list above, the three least common IDs are `45`, `78`, and `55`; these multiply together to produce `193050`.

Analyze your list of IDs again. **What do you get if you multiply together the three IDs which appear least often?**

## Part Two: Solution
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
