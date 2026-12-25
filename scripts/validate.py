"""Run repository checks with Python 3.11+ and the pinned Rust toolchain."""

import argparse
import csv
import os
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

from parallel_recovery import Result, is_recovery, run_recovery_batch

ROOT = Path(__file__).resolve().parents[1]


def read_register(name, columns):
    with (ROOT / "docs" / name).open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if reader.fieldnames != columns:
            raise ValueError(f"{name}: unexpected columns")
        rows = list(reader)
    if not rows or any(None in row or any(value is None for value in row.values()) for row in rows):
        raise ValueError(f"{name}: empty register or inconsistent columns")
    identifiers = [row[columns[0]] for row in rows]
    if not all(identifiers) or len(identifiers) != len(set(identifiers)):
        raise ValueError(f"{name}: missing or duplicate IDs")
    return rows


def check_documents():
    requirements = read_register(
        "implementation-register.csv",
        ["requirement_id", "priority", "subsystem", "requirement", "status"],
    )
    sources = read_register(
        "source-register.csv",
        ["source_id", "title", "product", "edition", "url", "evidence_kind", "coverage_status", "notes"],
    )
    spec = (ROOT / "docs/implementation-order.md").read_text(encoding="utf-8")
    expected = []
    priorities = []
    for section in re.split(r"^## ", spec, flags=re.MULTILINE):
        heading = re.match(r"Priority (\d+) — (.+)\n", section)
        if not heading:
            continue
        priority, subsystem = heading.groups()
        priorities.append(int(priority))
        for number, requirement in enumerate(re.findall(r"^- (.+)$", section, re.MULTILINE), 1):
            expected.append((f"P{int(priority):02}-{number:02}", str(int(priority)), subsystem, requirement))
    actual = [tuple(row[key] for key in ["requirement_id", "priority", "subsystem", "requirement"]) for row in requirements]
    if expected != actual:
        raise ValueError("Markdown requirements and CSV IDs, order or text differ")
    if priorities != list(range(1, len(priorities) + 1)):
        raise ValueError("Priority headings must be sequential")
    summary = f"{len(requirements)} proposed requirements across {len(priorities)} ordered systems"
    for name in ["README.md", "docs/implementation-order.md"]:
        if summary not in (ROOT / name).read_text(encoding="utf-8"):
            raise ValueError(f"{name}: requirement summary is out of date")
    if f"records {len(sources)} references" not in spec:
        raise ValueError("Implementation order: source count is out of date")

    paths = subprocess.check_output(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", "*.md"],
        cwd=ROOT,
    ).decode().split("\0")
    for name in filter(None, paths):
        path = ROOT / name
        for target in re.findall(r"\[[^\]]*\]\(([^\s)]+)\)", path.read_text(encoding="utf-8")):
            url = urlsplit(target)
            if not url.scheme and not url.netloc and url.path:
                if not (path.parent / unquote(url.path)).exists():
                    raise ValueError(f"{name}: broken local link {target}")
    print(f"Documents OK: {len(requirements)} requirements, {len(priorities)} systems, {len(sources)} sources.", flush=True)


def check_test_lists():
    """Every file in tests/ must be a module of exactly one of the two test programs."""
    folder = ROOT / "crates/sim-core/tests"
    programs = ["foundation", "strategy"]
    listed = []
    for program in programs:
        listed += re.findall(r"^mod (\w+);$", (folder / f"{program}.rs").read_text(encoding="utf-8"), re.MULTILINE)
    present = [path.stem for path in folder.glob("*.rs") if path.stem not in programs]
    if sorted(listed) != sorted(present):
        wrong = ", ".join(sorted(set(listed) ^ set(present))) or "a file listed twice"
        raise ValueError(f"crates/sim-core/tests: list every file once in foundation.rs or strategy.rs ({wrong})")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    scope = parser.add_mutually_exclusive_group()
    scope.add_argument("--docs-only", action="store_true", help="skip Rust checks")
    scope.add_argument("--quick", action="store_true", help="skip release builds and long replay/recovery checks")
    parser.add_argument("--skip-tests", action="store_true", help="leave out the Rust tests, which CI runs in parallel jobs")
    parser.add_argument("--recovery-workers", type=int, choices=range(1, 5), default=4, help="parallel independent replay commands (1..4; default 4)")
    args = parser.parse_args()
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    check_documents()
    check_test_lists()
    commands = [["git", "diff", "--check"]]
    if not args.docs_only:
        commands += [
            [sys.executable, "scripts/test_parallel_recovery.py"],
            [sys.executable, "scripts/test_native_launch.py"],
            [sys.executable, "scripts/test_simulation_tests.py"],
            [sys.executable, "scripts/test_reference_data.py"],
            [sys.executable, "scripts/test_hydrology.py"],
            [sys.executable, "scripts/test_map_atlas.py"],
            [sys.executable, "scripts/test_administrative_geometry.py"],
            [sys.executable, "scripts/build_synthetic_world.py", "--check"],
            [sys.executable, "scripts/build_movements_data.py", "--check"],
            [sys.executable, "scripts/build_statutory_world.py", "--check"],
            [sys.executable, "scripts/build_executive_identity_world.py", "--check"],
            [sys.executable, "scripts/build_governing_institutions_world.py", "--check"],
            [sys.executable, "scripts/build_demographic_world.py", "--check"],
            [sys.executable, "scripts/build_social_membership_world.py", "--check"],
            [sys.executable, "scripts/build_sector_production_world.py", "--check"],
            [sys.executable, "scripts/build_industry_investment_world.py", "--check"],
            [sys.executable, "scripts/build_industry_lifecycle_world.py", "--check"],
            [sys.executable, "scripts/build_industrial_trade_world.py", "--check"],
            [sys.executable, "scripts/build_business_world.py", "--check"],
            [sys.executable, "scripts/build_consumption_world.py", "--check"],
            [sys.executable, "scripts/build_business_costs_world.py", "--check"],
            [sys.executable, "scripts/build_business_finance_world.py", "--check"],
            [sys.executable, "scripts/build_private_investment_world.py", "--check"],
            [sys.executable, "scripts/build_private_payroll_world.py", "--check"],
            [sys.executable, "scripts/build_bilateral_agreements_world.py", "--check"],
            [sys.executable, "scripts/build_grand_strategy_world.py", "--check"],
            [sys.executable, "scripts/build_constitution_data.py", "--check"],
            [sys.executable, "scripts/build_sounds.py", "--validate"],
            [sys.executable, "scripts/import_country_geometry.py", "--validate"],
            [sys.executable, "scripts/import_hydrology.py", "--validate"],
            [sys.executable, "scripts/build_cities.py", "--validate"],
            [sys.executable, "scripts/import_administrative_geometry.py", "--validate"],
            ["cargo", "fmt", "--all", "--", "--check"],
            ["cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"],
            ["cargo", "test", "--workspace", "--locked"],
            ["cargo", "doc", "--workspace", "--no-deps", "--locked"],
            ["cargo", "build", "--workspace", "--release", "--locked"],
            ["cargo", "run", "-p", "headless", "--release", "--locked", "--", "--verify"],
            ['cargo', 'run', '-p', 'headless', '--example', 'recovery', '--release', '--locked', '--', '--content', 'data/synthetic-bilateral-agreements-test.json'],
            ['cargo', 'run', '-p', 'headless', '--example', 'recovery', '--release', '--locked', '--', '--content', 'data/synthetic-bilateral-agreements-test.json', '--contested-transition'],
            ['cargo', 'run', '-p', 'headless', '--example', 'recovery', '--release', '--locked', '--', '--content', 'data/initial-2000-private-payroll.json'],
            ['cargo', 'run', '-p', 'headless', '--example', 'recovery', '--release', '--locked', '--', '--content', 'data/initial-2000-private-payroll.json', '--contested-transition'],
            ['cargo', 'run', '-p', 'headless', '--example', 'recovery', '--release', '--locked', '--', '--content', 'data/synthetic-private-payroll-test.json'],
            ['cargo', 'run', '-p', 'headless', '--example', 'recovery', '--release', '--locked', '--', '--content', 'data/synthetic-private-payroll-test.json', '--contested-transition'],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-private-investment.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-private-investment.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-private-investment-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-private-investment-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-business-finance.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-business-finance-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-business-finance-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-business-costs.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-business-costs.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-business-costs-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-business-costs-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-delivered-consumption.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-delivered-consumption.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-delivered-consumption-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-delivered-consumption-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-businesses.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-businesses.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-businesses-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-businesses-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-industrial-trade.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-industrial-trade.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-industrial-trade-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-industrial-trade-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-industry-lifecycle.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-industry-lifecycle.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-industry-lifecycle-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-industry-lifecycle-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-industry-investment.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-industry-investment.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-industry-investment-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-industry-investment-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-sector-production.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-sector-production.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-sector-production-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-sector-production-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-overlapping-memberships.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-overlapping-memberships.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-overlapping-memberships-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-overlapping-memberships-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-demographic-balances.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-demographic-balances.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-demographic-balances-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-demographic-balances-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-statistical-history.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-statistical-history.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-executive-identities.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-executive-identities.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-statutory-authority.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-statutory-authority.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-stable-elections.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-stable-elections.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-statistical-history-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-statistical-history-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-governing-institutions.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-governing-institutions.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-bookmark-identities.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-bookmark-identities.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-project-events.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-project-events.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-event-references.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-event-references.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-national-reserves.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-national-reserves.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-party-preferences.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-party-preferences.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-technology-eligibility.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-technology-eligibility.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-interest-accrual.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-interest-accrual.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-cash-management.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-cash-management.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-debt-maturities.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-debt-maturities.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-fiscal-ai.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-fiscal-ai.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-observed.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-undertakings.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-undertakings.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-territorial.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-territorial.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-observed.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-markets.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-finance.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-constitutions.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-commitments.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-cabinet.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-cabinet.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-elections.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-elections.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-dated-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-market-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-finance-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-constitution-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-constitution-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-commitment-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-cabinet-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-election-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-subnational-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-subnational-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-territorial-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-territorial-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-undertakings-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-fiscal-plans-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-income-bands.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-income-bands.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-national-fiscal-ai-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-national-fiscal-ai-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-debt-maturities-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-debt-maturities-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-cash-management-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-cash-management-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-interest-accrual-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-interest-accrual-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-technology-eligibility-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-technology-eligibility-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-sovereignty-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-sovereignty-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-party-preferences-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-party-preferences-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-national-reserves-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-national-reserves-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-stable-elections-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-stable-elections-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-project-events-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-project-events-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-event-references-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-event-references-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-fiscal-plans.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/initial-2000-fiscal-plans.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-income-bands-test.json"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-income-bands-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-fiscal-plans-test.json", "--contested-transition"],
            ["cargo", "run", "-p", "headless", "--example", "recovery", "--release", "--locked", "--", "--content", "data/synthetic-undertakings-test.json", "--contested-transition"],
        ]
    env = dict(os.environ, RUSTDOCFLAGS="-D warnings")
    if args.quick:
        commands = [command for command in commands if "--release" not in command]

    if args.skip_tests:
        commands = [command for command in commands if command[:2] != ["cargo", "test"]]

    independent = []
    for command in commands:
        if is_recovery(command):
            independent.append(command)
        else:
            if independent:
                raise ValueError("Recovery examples must follow all dependent validation commands")
            print(f"+ {' '.join(command)}", flush=True)
            subprocess.run(command, cwd=ROOT, env=env, check=True)

    def execute(command):
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, encoding="utf-8", errors="replace", check=False)
        return Result(tuple(command), result.returncode, result.stdout)

    def emit(result):
        print(f"+ {' '.join(result.command)}", flush=True)
        print(result.output, end="" if result.output.endswith("\n") else "\n", flush=True)

    if independent:
        print(f"Checking {len(independent)} independent recovery commands with {args.recovery_workers} workers; all command/output blocks are retained in input order.", flush=True)
        run_recovery_batch(independent, args.recovery_workers, execute, emit)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Validation failed: {error}", file=sys.stderr)
        sys.exit(1)
