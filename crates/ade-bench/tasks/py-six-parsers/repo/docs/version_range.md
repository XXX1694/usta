# Version ranges

`matches(range_text, version_text)` returns `True` when the version lies in the range and
`False` when it does not. Both texts are always read to the end: an error in either of them is
raised, whatever the other one says.

## Versions

1. `MAJOR.MINOR.PATCH`, then optionally `-` and a prerelease, then optionally `+` and a build.
2. The three numbers are digits without leading zeros. `0` is fine.
3. Prerelease and build are one or more identifiers separated by points. An identifier is one or
   more digits, letters and hyphens. In a prerelease an identifier that has only digits has no
   leading zeros; in a build it may have them.
4. There is no `v` in front and no blank anywhere.

Order: the three numbers are compared one after the other as numbers. With the same numbers, a
version with a prerelease is smaller than one without. Two prereleases are compared identifier
by identifier from the left: identifiers of digits as numbers, others character by character in
the order of ASCII, digits below others; when all are equal, the shorter prerelease is smaller.
The build is ignored: `1.0.0+a` and `1.0.0+b` are equal.

`1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-alpha.beta < 1.0.0-beta.2 < 1.0.0-beta.11 < 1.0.0`

## Ranges

1. A range is one or more alternatives separated by `||`. The version has to match one of them.
   Spaces around `||` and at both ends of the range are ignored. An empty alternative is an
   error.
2. An alternative is one or more conditions separated by one or more spaces. The version has to
   meet all of them.
3. A condition is a version with one of the operators `=`, `>`, `>=`, `<`, `<=`, `~`, `^`
   directly in front, or without an operator, which means `=`.
4. An alternative can also be `A - B`: two versions without operators and a hyphen with at least
   one space on both sides. It means `>=A <=B`. It has no other conditions beside it.
5. The version in a condition has no build.
6. The version in a condition may be partial: PATCH, or MINOR and PATCH, or all three are open.
   An open place is left out or written as `x`, `X` or `*`. After an open place all places are
   open: `1.x.3` is an error. A left out place has nothing after it, so at least one place is
   written. A partial version has no prerelease.

| Condition | Means |
| - | - |
| `1.2`, `1.2.x`, `=1.2` | `>=1.2.0 <1.3.0` |
| `1`, `1.x`, `1.x.x` | `>=1.0.0 <2.0.0` |
| `*`, `>=*`, `<=*` | every version |
| `>1.2` / `>1` | `>=1.3.0` / `>=2.0.0` |
| `>=1.2` / `<1.2` | `>=1.2.0` / `<1.2.0` |
| `<=1.2` / `<=1` | `<1.3.0` / `<2.0.0` |
| `>*`, `<*` | no version |
| `~1.2.3` / `~1.2` / `~1` | `>=1.2.3 <1.3.0` / `>=1.2.0 <1.3.0` / `>=1.0.0 <2.0.0` |
| `^1.2.3` / `^0.2.3` / `^0.0.3` | `>=1.2.3 <2.0.0` / `>=0.2.3 <0.3.0` / `>=0.0.3 <0.0.4` |
| `^1.2` / `^0.0` / `^0` | `>=1.2.0 <2.0.0` / `>=0.0.0 <0.1.0` / `>=0.0.0 <1.0.0` |
| `~*`, `^*` | error |

`^` allows changes to the right of the first place that is not 0. When all written places are 0,
the last written place counts as that place: `^0.0.0` is `>=0.0.0 <0.0.1`.

## Prereleases

A version with a prerelease matches an alternative only when it meets all conditions and at least
one version in the alternative, as it is written there, has a prerelease and the same MAJOR, MINOR
and PATCH. So `>=1.2.3-beta.2` matches `1.2.3-beta.4` and `1.3.0`, but not `1.3.0-beta.1`, and
neither `1.x` nor `*` matches `1.3.0-beta.1`.
