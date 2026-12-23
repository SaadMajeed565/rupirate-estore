import { useEffect, useMemo, useState } from 'react';
import type { ReactNode } from 'react';
import { inputClass, selectClass } from './FormField';

export type GridColumn<T> = {
    key: string;
    label: string;
    /** Cell renderer. */
    render: (row: T) => ReactNode;
    /** Comparable value for client-side sorting (loaded rows). */
    sortValue?: (row: T) => string | number;
    align?: 'left' | 'right';
    defaultHidden?: boolean;
    /** Secondary column: hidden below md so priority columns fit phones. */
    hideOnMobile?: boolean;
};

export type GridMassAction = {
    value: string;
    label: string;
    confirm?: string;
    run: (ids: number[]) => void;
};

/** Download selected rows as CSV (client-side, loaded rows only). */
export function exportSelectionCsv<T>(
    filename: string,
    rows: T[],
    columns: { label: string; value: (row: T) => string | number }[],
) {
    const esc = (v: string | number) => `"${String(v).replaceAll('"', '""')}"`;
    const lines = [
        columns.map((c) => esc(c.label)).join(','),
        ...rows.map((r) => columns.map((c) => esc(c.value(r))).join(',')),
    ];
    const url = URL.createObjectURL(new Blob([lines.join('\n')], { type: 'text/csv' }));
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
}

type Props<T> = {
    /** Stable id; column visibility persists per grid in localStorage. */
    id: string;
    rows: T[];
    columns: GridColumn<T>[];
    rowId: (row: T) => number;
    /** Text the built-in search matches against (loaded rows). Omit to hide search. */
    searchText?: (row: T) => string;
    searchPlaceholder?: string;
    massActions?: GridMassAction[];
    emptyTitle: string;
    emptyHint?: string;
    /** Client pagination page size; omit when the server paginates. */
    pageSize?: number;
    toolbar?: ReactNode;
};

/**
 * Shared admin datagrid (Phase 6d): search, column sorting, column
 * visibility (persisted), row selection with mass actions, and
 * optional client pagination. Server-paginated lists keep their
 * server search/filters/pagination and use the grid for uniform
 * columns + selection + mass actions over the loaded page.
 */
export default function DataGrid<T>({
    id,
    rows,
    columns,
    rowId,
    searchText,
    searchPlaceholder = 'Search...',
    massActions = [],
    emptyTitle,
    emptyHint,
    pageSize,
    toolbar,
}: Props<T>) {
    const storageKey = `datagrid-columns-${id}`;
    const [hidden, setHidden] = useState<string[]>(() => columns.filter((c) => c.defaultHidden).map((c) => c.key));
    const [query, setQuery] = useState('');
    const [sort, setSort] = useState<{ key: string; dir: 1 | -1 } | null>(null);
    const [selected, setSelected] = useState<number[]>([]);
    const [action, setAction] = useState('');
    const [page, setPage] = useState(1);
    const [columnsOpen, setColumnsOpen] = useState(false);

    useEffect(() => {
        try {
            const saved = window.localStorage.getItem(storageKey);
            if (saved) setHidden(JSON.parse(saved) as string[]);
        } catch {
            // Corrupt preference: fall back to defaults.
        }
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [storageKey]);

    useEffect(() => {
        setSelected([]);
        setPage(1);
    }, [rows]);

    function toggleColumn(key: string, visible: boolean) {
        const next = visible ? hidden.filter((k) => k !== key) : [...hidden, key];
        setHidden(next);
        try {
            window.localStorage.setItem(storageKey, JSON.stringify(next));
        } catch {
            // Storage unavailable; visibility still applies this session.
        }
    }

    const visibleColumns = columns.filter((column) => !hidden.includes(column.key));

    const filtered = useMemo(() => {
        let out = rows;
        if (searchText && query.trim()) {
            const needle = query.trim().toLowerCase();
            out = out.filter((row) => searchText(row).toLowerCase().includes(needle));
        }
        if (sort) {
            const column = columns.find((c) => c.key === sort.key);
            if (column?.sortValue) {
                out = [...out].sort((a, b) => {
                    const av = column.sortValue!(a);
                    const bv = column.sortValue!(b);
                    const cmp =
                        typeof av === 'number' && typeof bv === 'number'
                            ? av - bv
                            : String(av).localeCompare(String(bv));
                    return cmp * sort.dir;
                });
            }
        }
        return out;
    }, [rows, query, sort, columns, searchText]);

    const pageCount = pageSize ? Math.max(1, Math.ceil(filtered.length / pageSize)) : 1;
    const currentPage = Math.min(page, pageCount);
    const pageRows = pageSize ? filtered.slice((currentPage - 1) * pageSize, currentPage * pageSize) : filtered;
    const allSelected = pageRows.length > 0 && pageRows.every((row) => selected.includes(rowId(row)));

    function toggleSort(column: GridColumn<T>) {
        if (!column.sortValue) return;
        setSort((current) =>
            current?.key === column.key
                ? { key: column.key, dir: current.dir === 1 ? -1 : 1 }
                : { key: column.key, dir: 1 },
        );
    }

    function applyMassAction() {
        const chosen = massActions.find((item) => item.value === action);
        if (!chosen || selected.length === 0) return;
        if (chosen.confirm && !confirm(chosen.confirm.replace('{count}', String(selected.length)))) return;
        chosen.run(selected);
        setSelected([]);
        setAction('');
    }

    return (
        <div>
            <div className="flex flex-col gap-3 border-b border-[var(--color-line)] px-4 py-3 sm:px-6 lg:flex-row lg:items-center lg:justify-between">
                <div className="flex flex-wrap items-center gap-2">
                    {searchText && (
                        <input
                            value={query}
                            onChange={(e) => {
                                setQuery(e.target.value);
                                setPage(1);
                            }}
                            placeholder={searchPlaceholder}
                            aria-label={searchPlaceholder}
                            className={`${inputClass} w-full py-2.5 sm:w-64`}
                        />
                    )}
                    {toolbar}
                </div>
                <div className="relative">
                    <button
                        type="button"
                        onClick={() => setColumnsOpen((open) => !open)}
                        className="rounded-full border border-[var(--color-line)] bg-surface px-4 py-2 text-sm hover:border-[var(--color-ink)]"
                        aria-expanded={columnsOpen}
                    >
                        Columns
                    </button>
                    {columnsOpen && (
                        <div className="absolute right-0 z-20 mt-2 w-52 rounded-[2px] border border-[var(--color-line)] bg-surface p-3 shadow-[0_8px_30px_rgba(0,0,0,0.12)]">
                            {columns.map((column) => (
                                <label key={column.key} className="flex items-center gap-2 py-1 text-sm">
                                    <input
                                        type="checkbox"
                                        checked={!hidden.includes(column.key)}
                                        onChange={(e) => toggleColumn(column.key, e.target.checked)}
                                        className="h-4 w-4 accent-[var(--color-moss)]"
                                    />
                                    {column.label}
                                </label>
                            ))}
                        </div>
                    )}
                </div>
            </div>

            {massActions.length > 0 && selected.length > 0 && (
                <div className="flex flex-col gap-3 border-b border-[var(--color-line)] bg-paper px-6 py-3 sm:flex-row sm:items-center sm:justify-between">
                    <p className="text-sm text-[var(--color-muted)]">
                        <span className="font-medium text-[var(--color-ink)]">{selected.length}</span> selected
                    </p>
                    <div className="flex flex-wrap items-center gap-2">
                        <select
                            value={action}
                            onChange={(e) => setAction(e.target.value)}
                            className={`${selectClass} w-auto`}
                            aria-label="Mass action"
                        >
                            <option value="">Mass action...</option>
                            {massActions.map((item) => (
                                <option key={item.value} value={item.value}>
                                    {item.label}
                                </option>
                            ))}
                        </select>
                        <button
                            type="button"
                            disabled={!action}
                            onClick={applyMassAction}
                            className="rounded-full bg-[var(--color-ink)] px-4 py-2.5 text-sm font-medium text-white disabled:opacity-40"
                        >
                            Apply
                        </button>
                        <button
                            type="button"
                            onClick={() => setSelected([])}
                            className="rounded-full px-3 py-2 text-xs text-[var(--color-muted)] underline underline-offset-4"
                        >
                            Clear
                        </button>
                    </div>
                </div>
            )}

            <div className="max-h-[72vh] overflow-auto">
                <table className="w-full text-left text-sm">
                    <thead className="bg-paper text-xs uppercase tracking-wide text-[var(--color-muted)]">
                        <tr>
                            {massActions.length > 0 && (
                                <th scope="col" className="sticky top-0 z-10 w-10 bg-paper px-3 py-2.5 sm:px-4">
                                    <input
                                        type="checkbox"
                                        aria-label="Select all rows"
                                        checked={allSelected}
                                        onChange={(e) => setSelected(e.target.checked ? pageRows.map(rowId) : [])}
                                        className="h-4 w-4 accent-[var(--color-moss)]"
                                    />
                                </th>
                            )}
                            {visibleColumns.map((column) => (
                                <th
                                    key={column.key}
                                    scope="col"
                                    aria-sort={
                                        sort?.key === column.key
                                            ? sort.dir === 1
                                                ? 'ascending'
                                                : 'descending'
                                            : undefined
                                    }
                                    className={`sticky top-0 z-10 bg-paper px-3 py-2.5 font-medium sm:px-4 ${column.align === 'right' ? 'text-right' : ''} ${column.hideOnMobile ? 'hidden md:table-cell' : ''}`}
                                >
                                    {column.sortValue ? (
                                        <button
                                            type="button"
                                            onClick={() => toggleSort(column)}
                                            className="inline-flex items-center gap-1 hover:text-[var(--color-ink)]"
                                        >
                                            {column.label}
                                            <span aria-hidden="true" className="text-[10px]">
                                                {sort?.key === column.key ? (sort.dir === 1 ? '▲' : '▼') : '↕'}
                                            </span>
                                        </button>
                                    ) : (
                                        column.label
                                    )}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {pageRows.length === 0 ? (
                            <tr>
                                <td
                                    colSpan={visibleColumns.length + (massActions.length > 0 ? 1 : 0)}
                                    className="px-6 py-14 text-center"
                                >
                                    <p className="font-serif text-2xl tracking-tight">{emptyTitle}</p>
                                    {emptyHint && <p className="mt-2 text-sm text-[var(--color-muted)]">{emptyHint}</p>}
                                </td>
                            </tr>
                        ) : (
                            pageRows.map((row) => (
                                <tr
                                    key={rowId(row)}
                                    className="border-t border-[var(--color-line)] align-middle hover:bg-paper"
                                >
                                    {massActions.length > 0 && (
                                        <td className="px-3 py-2.5 sm:px-4">
                                            <input
                                                type="checkbox"
                                                aria-label={`Select row ${rowId(row)}`}
                                                checked={selected.includes(rowId(row))}
                                                onChange={(e) =>
                                                    setSelected((current) =>
                                                        e.target.checked
                                                            ? [...current, rowId(row)]
                                                            : current.filter((value) => value !== rowId(row)),
                                                    )
                                                }
                                                className="h-4 w-4 accent-[var(--color-moss)]"
                                            />
                                        </td>
                                    )}
                                    {visibleColumns.map((column) => (
                                        <td
                                            key={column.key}
                                            className={`px-3 py-2.5 sm:px-4 ${column.align === 'right' ? 'text-right' : ''} ${column.hideOnMobile ? 'hidden md:table-cell' : ''}`}
                                        >
                                            {column.render(row)}
                                        </td>
                                    ))}
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>

            {pageSize && filtered.length > pageSize && (
                <div className="flex items-center justify-between border-t border-[var(--color-line)] px-6 py-3 text-sm text-[var(--color-muted)]">
                    <span>
                        {filtered.length} rows · page {currentPage} of {pageCount}
                    </span>
                    <span className="flex gap-2">
                        <button
                            type="button"
                            disabled={currentPage <= 1}
                            onClick={() => setPage(currentPage - 1)}
                            className="rounded-full border border-[var(--color-line)] bg-surface px-3.5 py-1.5 disabled:opacity-40"
                        >
                            Previous
                        </button>
                        <button
                            type="button"
                            disabled={currentPage >= pageCount}
                            onClick={() => setPage(currentPage + 1)}
                            className="rounded-full border border-[var(--color-line)] bg-surface px-3.5 py-1.5 disabled:opacity-40"
                        >
                            Next
                        </button>
                    </span>
                </div>
            )}
        </div>
    );
}
