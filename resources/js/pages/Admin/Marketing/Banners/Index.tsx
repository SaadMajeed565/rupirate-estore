import { MarketingIndex } from '../../../../components/admin/MarketingCrud';
import { bannersResource } from '../../../../components/admin/marketingResources';
import type { Paginator, Banner } from '../../../../types';

export default function Index({ banners }: { banners: Paginator<Banner> }) {
    return <MarketingIndex resource={bannersResource} paginator={banners} />;
}
