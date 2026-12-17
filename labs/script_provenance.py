"""Toy ordered-script observer. Defaults remain distinct from observations."""
import sys

SCENES = ("reserve", "check-in", "measure", "clean", "return")


def annotate(seen):
    """Return provenance for the prefix ending at the final observed scene."""
    frontier = seen.bit_length()
    return tuple("observed" if seen & (1 << i) else
                 "default" if i < frontier else "unresolved"
                 for i in range(len(SCENES)))


def test():
    for mask in range(1 << len(SCENES)):
        observed = {i for i in range(len(SCENES)) if (mask // 2**i) % 2}
        expected = tuple("observed" if i in observed else
                         "default" if any(j > i for j in observed) else
                         "unresolved" for i in range(len(SCENES)))
        assert annotate(mask) == expected
    print("32 provenance comparisons passed")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        for scene, status in zip(SCENES, annotate(0b00101)):
            print(f"{scene}: {status}")
