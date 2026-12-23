# Python & Rust · Maths for AI

**Venkat Reddy** · [Start with Day 1](notebooks/01_division.ipynb) · [Jump to the ranking example](notebooks/07_cosine.ipynb) · [Try the final project](notebooks/14_evaluation.ipynb)

I started learning Rust alongside Python because I wanted to understand where memory and performance matter in AI applications. Before timing anything, I wanted to know if I could get both languages to agree on the maths.

Take a gaming thumbnail with three clicks from eight impressions. What does each line print?

```python
print(3 / 8)  # 0.375
```

```rust
fn main() {
    println!("{}", 3 / 8);           // 0
    println!("{}", 3.0_f64 / 8.0);   // 0.375
}
```

Convert to floating point before dividing. Converting the zero afterwards gives you a more precise-looking zero.

## Pick a lesson

Days 1–5 cover the basics of programming and statistics. Days 6–8 use vectors to score clips. Days 9–12 fit and test a one-weight model. Days 13–14 turn scores into click predictions and count the mistakes. All examples use small synthetic datasets, so you can check the maths by hand.

| Day | Notebook | Question | Examples |
| --- | --- | --- | --- |
| 01 | [Click-through rate](notebooks/01_division.ipynb) | Why can three clicks show up as zero? | [Python](examples/python/01_division.py) · [Rust](examples/rust/01_division.rs) |
| 02 | [Counting with conditions](notebooks/02_loops.ipynb) | Does a viewer who stayed exactly 15 seconds count? | [Python](examples/python/02_loops.py) · [Rust](examples/rust/02_loops.rs) |
| 03 | [Functions and the mean](notebooks/03_mean.ipynb) | Can one long view double the average? | [Python](examples/python/03_mean.py) · [Rust](examples/rust/03_mean.rs) |
| 04 | [Variation in watch time](notebooks/04_spread.ipynb) | Which clip has the more predictable audience? | [Python](examples/python/04_spread.py) · [Rust](examples/rust/04_spread.rs) |
| 05 | [Conditional probability](notebooks/05_probability.ipynb) | Are returning viewers more likely to click? | [Python](examples/python/05_probability.py) · [Rust](examples/rust/05_probability.rs) |
| 06 | [Vectors and dot products](notebooks/06_dot_product.ipynb) | How do two tags become a ranking score? | [Python](examples/python/06_dot_product.py) · [Rust](examples/rust/06_dot_product.rs) |
| 07 | [Cosine similarity and retrieval](notebooks/07_cosine.ipynb) | Why can the top search result change after normalization? | [Python](examples/python/07_cosine.py) · [Rust](examples/rust/07_cosine.rs) |
| 08 | [Matrix multiplication and batches](notebooks/08_matrix.ipynb) | How can we score three clips in one batch? | [Python](examples/python/08_matrix.py) · [Rust](examples/rust/08_matrix.rs) |
| 09 | [Linear regression and squared error](notebooks/09_loss.ipynb) | How far off is a watch-time prediction? | [Python](examples/python/09_loss.py) · [Rust](examples/rust/09_loss.rs) |
| 10 | [Derivatives and gradient checks](notebooks/10_gradient.ipynb) | Which direction should the weight move? | [Python](examples/python/10_gradient.py) · [Rust](examples/rust/10_gradient.rs) |
| 11 | [Training with gradient descent](notebooks/11_training.ipynb) | Can a model find the weight without being told it is 2? | [Python](examples/python/11_training.py) · [Rust](examples/rust/11_training.rs) |
| 12 | [Testing on unseen clips](notebooks/12_holdout.ipynb) | Does the fitted model beat a simple baseline? | [Python](examples/python/12_holdout.py) · [Rust](examples/rust/12_holdout.rs) |
| 13 | [From a score to a probability](notebooks/13_sigmoid.ipynb) | What does a negative score mean for a click? | [Python](examples/python/13_sigmoid.py) · [Rust](examples/rust/13_sigmoid.rs) |
| 14 | [Mini project · Evaluating click predictions](notebooks/14_evaluation.ipynb) | What do we lose when we raise the cutoff? | [Python](examples/python/14_evaluation.py) · [Rust](examples/rust/14_evaluation.rs) |

## Run one notebook

1. Download and extract the repository ZIP, or clone the project. Each notebook also works on its own.
2. Open the folder in JupyterLab or VS Code with the Jupyter extension. Choose a Python 3 kernel. If you use Anaconda, start from the Anaconda Prompt with your environment active.
3. For both languages, [install Rust with rustup](https://doc.rust-lang.org/book/ch01-01-installation.html). On Windows, follow the installer prompts for C++ build tools if needed. Restart your terminal and editor, then check that `rustc --version` works.
4. Run the first cell once, even if its code is collapsed. Run the remaining cells in order with **Shift + Enter**. Predict the answer before you look at the saved output. Try the exercise by changing the inputs in both languages.

If you need JupyterLab, run these commands in your Python environment from the project folder.

```sh
python -m pip install jupyterlab
python -m jupyterlab
```

The first cell registers a local [IPython cell magic](https://ipython.readthedocs.io/en/stable/config/custommagics.html) called `%%rust`. It compiles the Rust code in a temporary folder, runs the program and captures numeric output. Each Rust cell is an independent program. Only run code you trust. No separate Rust kernel, model downloads, API keys or external datasets are needed.

If `rustc` is unavailable, the Rust cell prints a skip message and Python still runs. If `%%rust` is unknown, rerun the setup cell. When the two outputs differ, check that both examples use the same inputs. Changing the exercise inputs can legitimately change the answer from the original.

## Work outside Jupyter

From the project root, try these commands. Use `./division` on Linux or macOS and `.\division.exe` in Windows PowerShell to run the compiled binary.

```sh
python examples/python/01_division.py
rustc --edition=2021 examples/rust/01_division.rs --crate-name division -o division
```

To run all 28 standalone programs and compare them with the original numerical answers, use Python 3.10+ and a working Rust compiler.

```sh
python check_examples.py
```

The checks allow small floating-point differences. They measure correctness for these inputs. Timing the notebook cells would include Rust compilation, so it would make a poor language benchmark.

For more practice, see my [maths for machine learning notes](https://github.com/VenkatReddyKatterapalli/math-for-machine-learning).
