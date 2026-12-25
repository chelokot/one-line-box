# Sources

The critic learns from Tyler Foust's published drawings. They are his copyright, so only links are kept here:

- https://x.com/TylerFoust13/media
- https://mymodernmet.com/continuous-line-drawing-tyler-foust/
- https://mymodernmet.com/tyler-foust-continuous-line-drawings
- https://mymodernmet.com/tyler-foust-one-line-drawing-portraits

`normalize.py` reduces every drawing, his and ours, to the same line with the same pen, so that paper, ink and scan quality cannot give anything away. Its input folder is not included.

- `critic.py`: his box against ours, patch by patch
- `yardstick.py`: how far his own other works are from his box
- `transfer.py`: learns his hand from the other works only, then judges his box against ours
- `board.py`: shuffled, unlabelled sheets for a blind judge
