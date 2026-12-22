import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { pagesResource } from '../../../../components/admin/marketingResources';
import type { CmsPage, MarketingLookups } from '../../../../types';

export default function Edit({ page, lookups }: { page: CmsPage; lookups: MarketingLookups }) {
    return <MarketingForm resource={pagesResource} record={page} lookups={lookups} />;
}
