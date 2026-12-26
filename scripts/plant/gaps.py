"""The greatest of some gaps, for the checks of scripts/plant.

Every comparison with a NaN is false. So `max` may leave one out, and `if gap > limit` lets it through. Here it counts as a gap without end.
"""

import math


def greatest(*gaps):
    """Like `max`, of one iterable or of several numbers. A NaN among them gives infinity, and so do no gaps at all."""
    if len(gaps) == 1:
        gaps = gaps[0]
    found = [float(gap) for gap in gaps]
    if not found or any(math.isnan(gap) for gap in found):
        return math.inf
    return max(found)


def sized(gap):
    """This gap, or infinity where it is a NaN. For gaps that keep their names beside them."""
    return math.inf if math.isnan(gap) else gap
