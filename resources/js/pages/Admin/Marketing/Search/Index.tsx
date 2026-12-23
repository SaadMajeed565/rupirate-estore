import { Link, router } from '@inertiajs/react';
import DataGrid, { exportSelectionCsv } from '../../../../components/admin/DataGrid';
import { MarketingIndex } from '../../../../components/admin/MarketingCrud';
import Pagination from '../../../../components/Pagination';
import { synonymsResource } from '../../../../components/admin/marketingResources';
import StatusBadge from '../../../../components/admin/StatusBadge';
import { formatDateShort } from '../../../../lib/date';
import type { Paginator, SearchSynonym, SearchTerm } from '../../../../types';

export default function Index({ terms, synonyms }: { terms: Paginator<SearchTerm>; synonyms: SearchSynonym[] }) {
    const synonymPaginator: Paginator<SearchSynonym> = {
        data: synonyms,
        links: [],
        total: synonyms.length,
        from: synonyms.length ? 1 : null,
        to: synonyms.length || null,
        last_page: 1,
        current_page: 1,
        per_page: synonyms.length || 1,
        prev_page_url: null,
        next_page_url: null,
        path: '/admin/marketing/search',
    };

    return (
        <MarketingIndex
            resource={synonymsResource}
            paginator={synonymPaginator}
            intro={
                <div className="mb-6 rounded-[2px] border border-[var(--color-line)] bg-surface">
                    <div className="border-b border-[var(--color-line)] px-6 py-4">
                        <h2 className="font-serif text-xl tracking-tight">Search terms</h2>
                        <p className="mt-1 text-sm text-[var(--color-muted)]">
                            What shoppers searched for, most popular first. Terms with zero results are where synonyms
                            or redirects help most.
                        </p>
                    </div>
                    <DataGrid
                        id="admin-search-terms"
                        rows={terms.data}
                        rowId={(term) => term.id}
                        emptyTitle="No searches logged yet"
                        massActions={[
                            {
                                value: 'export',
                                label: 'Export selected CSV',
                                run: (ids) =>
                                    exportSelectionCsv(
                                        'search-terms.csv',
                                        terms.data.filter((term) => ids.includes(term.id)),
                                        [
                                            { label: 'ID', value: (term) => term.id },
                                            { label: 'Term', value: (term) => term.term },
                                            { label: 'Searches', value: (term) => term.searches },
                                            {
                                                label: 'Zero-result searches',
                                                value: (term) => term.zero_result_searches,
                                            },
                                            { label: 'Last results', value: (term) => term.last_results_count },
                                            { label: 'Last searched', value: (term) => term.last_searched_at ?? '' },
                                        ],
                                    ),
                            },
                            {
                                value: 'delete',
                                label: 'Delete',
                                confirm: 'Delete {count} selected search terms? This cannot be undone.',
                                run: (ids) =>
                                    router.post(
                                        '/admin/bulk/search-terms',
                                        { action: 'delete', ids },
                                        { preserveScroll: true },
                                    ),
                            },
                        ]}
                        columns={[
                            {
                                key: 'term',
                                label: 'Term',
                                sortValue: (term) => term.term,
                                render: (term) => (
                                    <>
                                        <span className="mr-2">{term.term}</span>
                                        {term.last_results_count === 0 && (
                                            <StatusBadge tone="clay">no results</StatusBadge>
                                        )}
                                    </>
                                ),
                            },
                            {
                                key: 'searches',
                                label: 'Searches',
                                sortValue: (term) => term.searches,
                                render: (term) => term.searches,
                            },
                            {
                                key: 'zero-result',
                                label: 'Zero-result',
                                hideOnMobile: true,
                                sortValue: (term) => term.zero_result_searches,
                                render: (term) => term.zero_result_searches,
                            },
                            {
                                key: 'last-results',
                                label: 'Last results',
                                hideOnMobile: true,
                                sortValue: (term) => term.last_results_count,
                                render: (term) => term.last_results_count,
                            },
                            {
                                key: 'last-searched',
                                label: 'Last searched',
                                hideOnMobile: true,
                                sortValue: (term) => term.last_searched_at ?? '',
                                render: (term) => (
                                    <span className="text-xs text-[var(--color-muted)]">
                                        {term.last_searched_at ? formatDateShort(term.last_searched_at) : '—'}
                                    </span>
                                ),
                            },
                        ]}
                    />
                    <Pagination paginator={terms} />
                </div>
            }
        >
            <p className="mt-4 text-xs text-[var(--color-muted)]">
                Popular searches are suggested to shoppers when a search finds nothing.{' '}
                <Link href="/products" className="underline underline-offset-4">
                    View storefront search
                </Link>
                <button
                    type="button"
                    className="ml-3 underline underline-offset-4"
                    onClick={() => router.reload({ only: ['terms'] })}
                >
                    Refresh terms
                </button>
            </p>
        </MarketingIndex>
    );
}
