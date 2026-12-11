#!/usr/bin/env python3
"""Report Core review by source file and function, retaining source references."""

import argparse
import csv
import json
import re
from collections import Counter, defaultdict
from pathlib import Path


REPORTS = Path(__file__).resolve().parents[2] / 'reports'
TYPE_KINDS = {'class', 'interface', 'type_alias', 'enum'}
UNREVIEWED = 'NOT_REVIEWED_THIS_PASS'
REVIEWED = 'SOURCE_REVIEWED_NATIVE'


def read_csv(name):
    with (REPORTS / name).open(encoding='utf-8-sig', newline='') as source:
        return list(csv.DictReader(source))


def declaration_key(row):
    return tuple(row[field] for field in (
        'upstream_path', 'line', 'owner', 'kind', 'upstream_name', 'access',
    ))


def ast_key(node):
    return (
        f"packages/core/{node['file']}", str(node['line']), node['owner'],
        node['kind'], node['name'], node['access'],
    )


def ast_counts(nodes):
    counts = Counter()
    for node in nodes:
        if node['kind'] in TYPE_KINDS:
            counts['type_or_class_rows'] += 1
        elif node['has_body']:
            counts['callable_rows_with_body'] += 1
        else:
            counts['signature_rows_without_body'] += 1
        if node['nested_in_callable']:
            counts['rows_nested_in_a_callable'] += 1
    return dict(counts)


def read_component_reviews():
    entries = read_csv('component-method-review.csv')
    by_key = {(e['upstream_path'], e['line'], e['upstream_method']): e for e in entries}
    if len(by_key) != len(entries):
        raise SystemExit('Component evidence contains ambiguous declaration keys.')
    return by_key


def component_evidence(pending, test_log, by_key):
    matches = []
    for row in pending:
        key = (row['upstream_path'], row['line'], row['upstream_name'])
        if key in by_key:
            matches.append(by_key[key])
    result = {
        'pending_rows_with_prior_component_review': len(matches),
        'pending_rows_without_match_in_component_review': len(pending) - len(matches),
        'prior_component_counts': dict(Counter(e['component_id'] for e in matches)),
    }
    if test_log:
        log = test_log.read_text(encoding='utf-8-sig')
        if re.search(r'^test result: FAILED\.', log, re.M):
            raise SystemExit('The supplied Cargo log contains failures.')
        passing = Counter(
            name.rsplit('::', 1)[-1]
            for name in re.findall(r'^test (\S+) \.\.\. ok$', log, re.M)
        )
        if not passing:
            raise SystemExit('The supplied Cargo log has no named passing tests.')
        evidence = Counter()
        for entry in matches:
            names = [name.strip() for name in entry['tests'].split(';') if name.strip()]
            found = sum(passing[name] == 1 for name in names)
            if names and found == len(names):
                evidence['all_fixture_names_match_current_pass'] += 1
            elif found:
                evidence['some_fixture_names_match_current_pass'] += 1
            else:
                evidence['no_fixture_name_matches_current_pass'] += 1
        result.update(evidence)
    return result


def combine_review_status(statuses):
    statuses = set(statuses)
    if statuses == {'source_reviewed'}:
        return 'source_reviewed'
    if statuses and statuses != {'pending'}:
        return 'partial'
    return 'pending'


def review_status(rows):
    native_statuses = {REVIEWED: 'source_reviewed', UNREVIEWED: 'pending'}
    return combine_review_status(native_statuses.get(row['c4_source_review'], 'partial') for row in rows)


def review_by_file_and_function(rows, nodes, prior_reviews):
    files = [row for row in read_csv('file-mapping.csv') if row['category'] == 'source']
    types_by_file = defaultdict(list)
    functions_by_id = defaultdict(list)
    for row in rows:
        path = row['upstream_path']
        node = nodes[declaration_key(row)]
        if node['callable_id'] is None:
            types_by_file[path].append(row)
        else:
            functions_by_id[(path, node['callable_id'])].append((row, node))

    functions = []
    for members in functions_by_id.values():
        implementations = [entry for entry in members if entry[1]['has_body']]
        row, node = (implementations or members)[0]
        declarations = [entry for entry, _ in members]
        status = review_status(entry for entry, _ in implementations or members)
        # Signature locations are references for an implemented function. Keep
        # a known partial signature disposition visible on that function.
        if any(entry['c4_source_review'] == 'PARTIAL_SOURCE_REVIEW' for entry in declarations):
            status = 'partial'
        prior_components = {
            prior_reviews[key]['component_id']
            for entry in declarations
            if (key := (entry['upstream_path'], entry['line'], entry['upstream_name'])) in prior_reviews
        }
        functions.append({
            'upstream_path': row['upstream_path'],
            'upstream_function': '::'.join(filter(None, (row['owner'], row['upstream_name']))),
            'kind': row['kind'],
            'is_static': node['is_static'],
            'is_local_function': node['nested_in_callable'],
            'source_kind': 'implementation' if node['has_body'] else 'signature_only',
            'source_locations': ', '.join(entry['line'] for entry in declarations),
            'rust_path': row['rust_path'],
            'rust_candidate': row['navigation_name'],
            'source_review': status,
            'prior_components': ', '.join(sorted(prior_components)),
            'evidence': ' | '.join(dict.fromkeys(
                entry['c4_evidence'] for entry in declarations
                if entry['c4_source_review'] != UNREVIEWED and entry['c4_evidence']
            )),
        })

    functions_by_file = defaultdict(list)
    for row in functions:
        functions_by_file[row['upstream_path']].append(row)
    review_files = []
    for file in files:
        path = file['upstream_path']
        function_states = Counter(row['source_review'] for row in functions_by_file[path])
        type_state = review_status(types_by_file[path]) if types_by_file[path] else ''
        file_states = set(function_states)
        if type_state:
            file_states.add(type_state)
        review_files.append({
            'upstream_path': path,
            'rust_path': file['rust_path'],
            'source_review': combine_review_status(file_states),
            'functions': len(functions_by_file[path]),
            'functions_source_reviewed': function_states['source_reviewed'],
            'functions_partial': function_states['partial'],
            'functions_pending': function_states['pending'],
            'type_contract_review': type_state,
        })
    return review_files, functions


def write_review_table(name, rows):
    with (REPORTS / name).open('w', encoding='utf-8-sig', newline='') as output:
        writer = csv.DictWriter(output, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ast', type=Path, help='JSON output of inventory.cjs for pinned Core')
    parser.add_argument('--test-log', type=Path, help='Cargo log with named passing tests')
    parser.add_argument('--write-review-tables', action='store_true', help='Write C4 file and function CSVs')
    args = parser.parse_args()
    if args.write_review_tables and not args.ast:
        parser.error('--write-review-tables requires --ast')

    rows = read_csv('c4-declaration-review.csv')
    pending = [row for row in rows if row['c4_source_review'] == UNREVIEWED]
    cases = read_csv('test-case-mapping.csv')
    case_status = Counter(row['status'] for row in cases)
    prior_reviews = read_component_reviews()
    result = {
        'declaration_rows': len(rows),
        'source_review_status': dict(Counter(row['c4_source_review'] for row in rows)),
        'pending_row_navigation': dict(Counter(row['navigation_status'] for row in pending)),
        'prior_component_evidence': component_evidence(pending, args.test_log, prior_reviews),
        'upstream_test_case_rows': len(cases),
        'upstream_test_case_status': dict(case_status),
        'upstream_test_case_rows_awaiting_full_disposition': sum(
            count for status, count in case_status.items()
            if status.endswith('_unreviewed') or status in {'partial_behavior', 'known_gap'}
        ),
    }
    if args.ast:
        nodes = json.loads(args.ast.read_text(encoding='utf-8-sig'))
        if Counter(map(declaration_key, rows)) != Counter(map(ast_key, nodes)):
            raise SystemExit('The AST and C4 inventories differ in path, line, kind or name.')
        pending_keys = {declaration_key(row) for row in pending}
        result['ast_counts'] = ast_counts(nodes)
        result['pending_ast_counts'] = ast_counts(
            node for node in nodes if ast_key(node) in pending_keys
        )
        if any('callable_id' not in node for node in nodes):
            raise SystemExit('Regenerate the AST with the current inventory.cjs.')
        review_files, functions = review_by_file_and_function(
            rows, {ast_key(node): node for node in nodes}, prior_reviews,
        )
        result['source_review_by_file'] = dict(Counter(row['source_review'] for row in review_files))
        result['source_review_by_function'] = dict(Counter(row['source_review'] for row in functions))
        result['function_kind_counts'] = dict(Counter(row['source_kind'] for row in functions))
        if args.write_review_tables:
            write_review_table('c4-file-review.csv', review_files)
            write_review_table('c4-function-review.csv', functions)
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
