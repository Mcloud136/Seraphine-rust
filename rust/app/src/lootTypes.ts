/** Wire types shared with `seraphine_core::loot` (camelCase JSON). */

export interface LootWallet {
  champion: number;
  cosmetic: number;
  mythic: number;
}

export interface LootItemView {
  lootId: string;
  name: string;
  description: string;
  type: string;
  displayCategory: string;
  count: number;
  value: number;
  rarity: string;
  tags: string[];
  redeemableStatus: string;
  itemStatus: string;
  isRental: boolean;
  isNew: boolean;
  tilePath: string;
  splashPath: string;
  iconPaths: string[];
  disenchantRecipeName: string;
  disenchantLootName: string;
  disenchantValue: number;
  upgradeLootName: string;
  upgradeEssenceName: string;
  upgradeEssenceValue: number;
  storeItemId: number;
  expiryTime: number;
  rentalSeconds: number;
  disenchantEligible: boolean;
  disenchantReasons: string[];
  upgradeEligible: boolean;
  upgradeReasons: string[];
  openEligible: boolean;
  openRecipeName: string;
  rerollEligible: boolean;
}

export interface LootOverview {
  items: LootItemView[];
  wallet: LootWallet;
  warnings: string[];
  connected: boolean;
  enabled: boolean;
  phase: string | null;
  quarantined: string[];
}

export interface RecipeSlotView {
  slotNumber: number;
  lootIds: string[];
  quantity: number;
  tags: string;
}

export interface RecipeOutputView {
  lootName: string;
  quantity: number;
}

export interface RecipeView {
  recipeName: string;
  type: string;
  crafterName: string;
  singleOpen: boolean;
  displayCategories: string;
  slots: RecipeSlotView[];
  outputs: RecipeOutputView[];
  supportedKind: string;
  supported: boolean;
  reasons: string[];
  consume: ConsumeView[];
  produce: ConsumeView[];
}

export interface ConsumeView {
  lootName: string;
  quantity: number;
}

export interface LootRecipes {
  lootId: string;
  recipes: RecipeView[];
}

export interface LootCraftSpec {
  lootId: string;
  repeat: number;
}

export interface PlanItem {
  lootId: string;
  recipeName: string;
  kind: string;
  repeat: number;
  countBefore: number;
  maxRepeat: number;
  consume: ConsumeView[];
  produce: ConsumeView[];
  recipeSignature: string;
  craftBody: string[];
  groupLootIds: string[];
  highRisk: boolean;
  value: number;
}

export interface RejectedPlanItem {
  lootId: string;
  code: string;
  reason: string;
}

export interface CraftPlan {
  planHash: string;
  batchKind: string;
  previewOnly: boolean;
  items: PlanItem[];
  rejected: RejectedPlanItem[];
  totalConsume: ConsumeView[];
  totalProduce: ConsumeView[];
  totalValue: number;
  highRisk: boolean;
  canExecute: boolean;
  reason: string;
  phase: string | null;
  wallet: LootWallet;
}

export interface LootItemResult {
  lootId: string;
  recipeName: string;
  repeat: number;
  state: string;
  detail: string;
  countBefore: number;
  countAfter: number | null;
}

export interface LootBatchResult {
  batchId: string;
  kind: string;
  state: string;
  items: LootItemResult[];
  stoppedEarly: boolean;
  planHash: string;
  detail: string;
  unknownLootIds: string[];
}

export interface LootProgressEvent {
  batchId: string;
  completed: number;
  total: number;
  currentLootId: string;
  state: string;
  detail: string;
}
