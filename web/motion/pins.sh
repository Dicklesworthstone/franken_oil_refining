# The commits the 3D plant's physics is built from: FrankenSim, and its siblings as its constellation.lock pins them.
# rch takes each from git, so an edit in progress in any of those checkouts never reaches the site.
bind=(
  --base HEAD --clean-overlay -o web/motion
  --dependency-base ../frankensim=8922a0e52085390339368071a2e3ce07b5b1fbee
  --dependency-base ../asupersync=7a0f2f55047c9405118d1717c74e51c27ec95196
  --dependency-base ../franken_networkx=ab73033517f47250ac9477148fc055f148e838b0
  --dependency-base ../franken_numpy=9b6b5828317dbeda36a6a9e53c8fa754527f0d0c
  --dependency-base ../frankenscipy=44c93c16bd84d52537acf47c56c698d46f344635
  --dependency-base ../frankensqlite=d5c68ea3ab4a938e4d6b38fdfbba86872c65e82f
  --dependency-base ../frankentorch=74df606bd5f1440d109deea115a0ab1bdf4cfd1b
)
