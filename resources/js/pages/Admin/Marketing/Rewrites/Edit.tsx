import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { rewritesResource } from '../../../../components/admin/marketingResources';
import type { UrlRewrite } from '../../../../types';

export default function Edit({ rewrite }: { rewrite: UrlRewrite }) {
    return <MarketingForm resource={rewritesResource} record={rewrite} />;
}
