export type DetailedBalance = Record<string, number>;

export type BalanceData = {
    total_amount: number;
    amount_currency: string;
    detailed: DetailedBalance;
};