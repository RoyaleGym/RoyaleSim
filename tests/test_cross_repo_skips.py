"""tools/cross_repo_skips.py, including the three ways a gate like it fails open.

The gate it guards runs only in the cross-repo workflow, where nothing in this suite can
watch it. So its behaviour is pinned here, on hand-written JUnit reports, and every case
that must REFUSE is exercised -- a checker nobody has seen refuse is the thing this whole
file exists to prevent.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
TOOL = ROOT / "tools" / "cross_repo_skips.py"

sys.path.insert(0, str(ROOT / "tools"))
import cross_repo_skips as C  # noqa: E402


def report(path: Path, cases: list[tuple[str, str | None]]) -> Path:
    """A JUnit report: ``(test name, skip reason or None)``."""
    body = []
    for name, reason in cases:
        if reason is None:
            body.append(f'<testcase classname="t" name="{name}"/>')
        else:
            body.append(
                f'<testcase classname="t" name="{name}">'
                f'<skipped message="{reason}" type="pytest.skip"/></testcase>'
            )
    path.write_text(
        '<?xml version="1.0" encoding="utf-8"?><testsuites><testsuite name="pytest">'
        + "".join(body)
        + "</testsuite></testsuites>",
        encoding="utf-8",
    )
    return path


def run(xml: Path, repo: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(TOOL), str(xml), repo], capture_output=True, text=True, cwd=ROOT
    )


def test_a_run_with_no_skips_passes(tmp_path: Path) -> None:
    r = run(report(tmp_path / "r.xml", [("test_a", None), ("test_b", None)]), "RoyaleGym")
    assert r.returncode == 0, r.stdout + r.stderr
    assert "0 skip(s), all declared" in r.stdout


def test_a_declared_skip_passes_and_the_reason_is_printed(tmp_path: Path) -> None:
    name = next(iter(C.ALLOWED["RoyaleViser"]))
    r = run(report(tmp_path / "r.xml", [(name, "whatever the test says today")]), "RoyaleViser")
    assert r.returncode == 0, r.stdout + r.stderr
    # The REASON PRINTED IS THIS FILE'S, not the test's: the declaration is what was
    # reviewed, and a test that later reworded its own message has not renegotiated it.
    assert "declared boundary" in r.stdout
    assert "private" in r.stdout
    assert "whatever the test says today" not in r.stdout


def test_an_undeclared_skip_is_refused(tmp_path: Path) -> None:
    """The case the whole file is for."""
    r = run(
        report(tmp_path / "r.xml", [("test_something_new", "royalesim is not built")]),
        "RoyaleGym",
    )
    assert r.returncode == 1, r.stdout + r.stderr
    assert "1 SKIP(S) THIS JOB DOES NOT ACCEPT" in r.stdout
    assert "test_something_new" in r.stdout


def test_a_skip_whose_wording_is_innocent_is_still_refused(tmp_path: Path) -> None:
    """The prose gate's opposite failure: a reason mentioning nothing engine-shaped.

    The word-list version passed anything that did not name the engine, so a test skipping
    with "not supported here" was invisible to it. This gate never reads the words.
    """
    r = run(report(tmp_path / "r.xml", [("test_quiet", "not supported here")]), "RoyaleViser")
    assert r.returncode == 1, r.stdout + r.stderr
    assert "test_quiet" in r.stdout


def test_an_xfail_is_not_a_skip(tmp_path: Path) -> None:
    """The gate refused three strict xfails on its first run, which is backwards.

    pytest writes an xfail into the report as a `<skipped>` element with
    `type="pytest.xfail"`. A strict xfail fails when it passes, so it is a documented
    expected failure that cannot rot quietly -- a stronger instrument than anything this
    gate lets through, not a weaker one.
    """
    p = tmp_path / "r.xml"
    p.write_text(
        '<testsuites><testsuite>'
        '<testcase classname="t" name="test_known_divergence">'
        '<skipped message="a tiebreak moved" type="pytest.xfail"/></testcase>'
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    r = run(p, "RoyaleGym")
    assert r.returncode == 0, r.stdout + r.stderr
    assert "0 skip(s), all declared" in r.stdout


def test_a_real_skip_beside_an_xfail_is_still_refused(tmp_path: Path) -> None:
    """The half that makes the test above evidence rather than a hole."""
    p = tmp_path / "r.xml"
    p.write_text(
        '<testsuites><testsuite>'
        '<testcase classname="t" name="test_known_divergence">'
        '<skipped message="a tiebreak moved" type="pytest.xfail"/></testcase>'
        '<testcase classname="t" name="test_quietly_absent">'
        '<skipped message="nothing to see" type="pytest.skip"/></testcase>'
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    r = run(p, "RoyaleGym")
    assert r.returncode == 1, r.stdout + r.stderr
    # Two assertions, not one `and`: this test has TWO claims -- the real skip is named and
    # the xfail beside it is not -- and a compound assert reports neither when it fails.
    assert "test_quietly_absent" in r.stdout
    assert "test_known_divergence" not in r.stdout


def test_a_missing_report_fails_rather_than_reading_as_clean(tmp_path: Path) -> None:
    """Absent must not look like empty.

    Four instruments in this project have been found unable to tell those apart in a single
    night. A gate that exits 0 because it read nothing is the worst of them, because it is
    the one that certifies.
    """
    r = run(tmp_path / "does_not_exist.xml", "RoyaleGym")
    assert r.returncode == 1, r.stdout + r.stderr
    assert "could not read the JUnit report" in r.stdout


def test_a_malformed_report_fails(tmp_path: Path) -> None:
    p = tmp_path / "r.xml"
    p.write_text("<testsuites><testcase", encoding="utf-8")
    r = run(p, "RoyaleGym")
    assert r.returncode == 1, r.stdout + r.stderr
    assert "could not read the JUnit report" in r.stdout


def test_an_unknown_repo_is_refused_rather_than_defaulting_to_empty(tmp_path: Path) -> None:
    """A repo with no block must not read as "nothing is allowed, and nothing skipped"."""
    r = run(report(tmp_path / "r.xml", []), "RoyaleNotAThing")
    assert r.returncode == 1, r.stdout + r.stderr
    assert "no declaration block" in r.stdout


def test_a_declaration_that_no_longer_fires_is_reported(tmp_path: Path) -> None:
    r = run(report(tmp_path / "r.xml", [("test_a", None)]), "RoyaleViser")
    assert r.returncode == 0, r.stdout + r.stderr
    assert "STALE DECLARATION" in r.stdout


def test_a_parametrised_case_matches_its_function_declaration(tmp_path: Path) -> None:
    """`test_x[midgame]` is declared by `test_x`, or six real declarations match nothing.

    Gym's vintage-split entry covers a test with five parameter ids. Keyed on the JUnit name
    they would every one be undeclared, and the gate would refuse the row whose configuration
    is correct -- a guard failing on exactly the thing it was told to allow.
    """
    name = "test_mock_and_rust_agree_on_setup_state"
    assert name in C.ALLOWED["RoyaleGym"]
    cases = [(f"{name}[{p}]", "the two engines are reading different card tables") for p in
             ("opening", "midgame", "overtime")]
    r = run(report(tmp_path / "r.xml", cases), "RoyaleGym")
    assert r.returncode == 0, r.stdout + r.stderr
    # the FULL name in the report, because which case skipped is the useful half
    assert "[midgame]" in r.stdout


@pytest.mark.parametrize("repo", sorted(C.ALLOWED))
def test_every_declaration_says_why(repo: str) -> None:
    """A name with no reason is a name somebody waved through."""
    for name, why in C.ALLOWED[repo].items():
        assert len(why) > 40, (repo, name, why)
        assert name.startswith("test_"), (repo, name)


def run_with_engine(tmp_path: Path, engine: str, xml: Path, repo: str) -> subprocess.CompletedProcess[str]:
    """The tool beside a stand-in ``royalesim`` module with this source, first on the path."""
    site = tmp_path / "site"
    site.mkdir()
    (site / "royalesim.py").write_text(engine, encoding="utf-8")
    code = (
        f"import sys, runpy; sys.path.insert(0, {str(site)!r}); sys.argv = {['tool', str(xml), repo]!r}; "
        f"runpy.run_path({str(TOOL)!r}, run_name='__main__')"
    )
    return subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, cwd=ROOT)


@pytest.mark.parametrize(("repo", "attribute"), [(r, a) for r, t in C.UNTIL_THE_ENGINE_HAS.items() for a in t])
def test_a_skip_that_waits_for_the_engine_ends_with_the_engine_that_has_it(
    tmp_path: Path, repo: str, attribute: str
) -> None:
    tests = C.UNTIL_THE_ENGINE_HAS[repo][attribute]
    xml = report(tmp_path / "r.xml", [(name, "the engine is too old") for name in tests])
    (tmp_path / "old").mkdir()
    (tmp_path / "new").mkdir()
    (tmp_path / "none").mkdir()
    old = run_with_engine(tmp_path / "old", "", xml, repo)
    assert old.returncode == 0, old.stdout + old.stderr
    assert old.stdout.count(f"waits for a royalesim that has {attribute}") == len(tests)
    new = run_with_engine(tmp_path / "new", f"{attribute} = ()", xml, repo)
    assert new.returncode == 1, new.stdout + new.stderr
    assert f"ENDED: the installed royalesim has {attribute}" in new.stdout
    assert all(name in new.stdout.split("DOES NOT ACCEPT")[1] for name in tests)
    none = run_with_engine(tmp_path / "none", "raise ImportError('no engine')", xml, repo)
    assert none.returncode == 1, none.stdout + none.stderr
    assert "cannot be imported" in none.stdout


def test_an_old_engine_excuses_no_other_skip(tmp_path: Path) -> None:
    xml = report(tmp_path / "r.xml", [("test_something_new", "the engine is too old")])
    r = run_with_engine(tmp_path, "", xml, "RoyaleGym")
    assert r.returncode == 1, r.stdout + r.stderr
    assert "test_something_new" in r.stdout


def test_no_test_is_declared_in_both_tables() -> None:
    for repo, table in C.UNTIL_THE_ENGINE_HAS.items():
        both = {name for tests in table.values() for name in tests} & set(C.ALLOWED[repo])
        assert not both, f"{repo}: {both}"
