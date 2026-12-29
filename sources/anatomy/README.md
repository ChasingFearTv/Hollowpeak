# Adult body sources

The base mesh and six young adult macro targets are MakeHuman core assets under CC0, retrieved from the [MPFB repository](https://github.com/makehumancommunity/mpfb2/tree/master/src/mpfb/data). The original paths are 3dobjs/base.obj and targets/macrodetails/*.target.gz. See [MakeHuman asset terms](https://static.makehumancommunity.org/mpfb/faq/is_it_really_free.html).

The two .bin files here are the original Hollowpeak body fields for the hand and foot joins and base garment coverage. Run python tools/anatomy.py res/bodies from the project root to rebuild the body fields. The program averages the three shape targets for each body, adapts the skeleton landmarks to the game's rest pose, then samples a symmetric distance field.

To rebuild the head meshes, run tools/face.py first and keep a copy of the resulting original .mesh files. Run python tools/chin.py with the directory of those originals. It writes both levels of detail to res/bodies. Only run this step on the original meshes.
