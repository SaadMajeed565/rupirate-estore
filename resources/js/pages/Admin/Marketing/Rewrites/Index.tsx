import { MarketingIndex } from '../../../../components/admin/MarketingCrud';
import { rewritesResource } from '../../../../components/admin/marketingResources';
import type { Paginator, UrlRewrite } from '../../../../types';

export default function Index({ rewrites }: { rewrites: Paginator<UrlRewrite> }) {
    return <MarketingIndex resource={rewritesResource} paginator={rewrites} />;
}
