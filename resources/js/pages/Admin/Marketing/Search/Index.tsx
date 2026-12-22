import { Link, router } from '@inertiajs/react';
import { MarketingIndex } from '../../../../components/admin/MarketingCrud';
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
                <div className="mb-6 rounded-[2px] border border-[var(--color-line)] bg-white">
                    <div className="border-b border-[var(--color-line)] px-6 py-4">
                        <h2 className="font-serif text-xl tracking-tight">Search terms</h2>
                        <p className="mt-1 text-sm text-[var(--color-muted)]">
                            What shoppers searched for, most popular first. Terms with zero results are where synonyms or
                            redirects help most.
                        </p>
                    </div>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="bg-[#faf8f4] text-[var(--color-muted)]">
                                <tr>
                                    <th className="px-6 py-3 font-medium">Term</th>
                                    <th className="px-6 py-3 font-medium">Searches</th>
                                    <th className="px-6 py-3 font-medium">Zero-result</th>
                                    <th className="px-6 py-3 font-medium">Last results</th>
                                    <th className="px-6 py-3 font-medium">Last searched</th>
                                </tr>
                            </thead>
                            <tbody>
                                {terms.data.length === 0 ? (
                                    <tr>
                                        <td colSpan={5} className="px-6 py-10 text-center text-[var(--color-muted)]">
                                            No searches logged yet.
                                        </td>
                                    </tr>
                                ) : (
                                    terms.data.map((term) => (
                                        <tr key={term.id} className="border-t border-[var(--color-line)]">
                                            <td className="px-6 py-3">
                                                <span className="mr-2">{term.term}</span>
                                                {term.last_results_count === 0 && (
                                                    <StatusBadge tone="clay">no results</StatusBadge>
                                                )}
                                            </td>
                                            <td className="px-6 py-3">{term.searches}</td>
                                            <td className="px-6 py-3">{term.zero_result_searches}</td>
                                            <td className="px-6 py-3">{term.last_results_count}</td>
                                            <td className="px-6 py-3 text-xs text-[var(--color-muted)]">
                                                {term.last_searched_at ? formatDateShort(term.last_searched_at) : '—'}
                                            </td>
                                        </tr>
                                    ))
                                )}
                            </tbody>
                        </table>
                    </div>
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
