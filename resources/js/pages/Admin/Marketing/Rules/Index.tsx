import { MarketingIndex } from '../../../../components/admin/MarketingCrud';
import { rulesResource } from '../../../../components/admin/marketingResources';
import type { Paginator, PriceRule } from '../../../../types';

export default function Index({ rules }: { rules: Paginator<PriceRule> }) {
    return <MarketingIndex resource={rulesResource} paginator={rules} />;
}
