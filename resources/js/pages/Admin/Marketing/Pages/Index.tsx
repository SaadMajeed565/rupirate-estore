import { MarketingIndex } from '../../../../components/admin/MarketingCrud';
import { pagesResource } from '../../../../components/admin/marketingResources';
import type { Paginator, CmsPage } from '../../../../types';

export default function Index({ pages }: { pages: Paginator<CmsPage> }) {
    return <MarketingIndex resource={pagesResource} paginator={pages} />;
}
