import { useState, useEffect } from 'react';

const STORAGE_KEY = 'track_expenses_data';

export const useTransactions = () => {
    const [transactions, setTransactions] = useState(() => {
        try {
            const saved = localStorage.getItem(STORAGE_KEY);
            return saved ? JSON.parse(saved) : [];
        } catch (e) {
            console.error("Failed to parse transactions:", e);
            return [];
        }
    });

    useEffect(() => {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(transactions));
    }, [transactions]);

    const addTransaction = (transaction) => {
        const newTransaction = {
            ...transaction,
            id: Date.now(),
            date: new Date().toISOString(),
        };
        setTransactions([newTransaction, ...transactions]);
    };

    const updateTransaction = (updatedTransaction) => {
        setTransactions(transactions.map(t => t.id === updatedTransaction.id ? updatedTransaction : t));
    };

    const deleteTransaction = (id) => {
        setTransactions(transactions.filter(t => t.id !== id));
    };

    const calculateTotal = () => {
        return transactions.reduce((acc, curr) => {
            const amount = Number(curr.amount) || 0;
            return curr.type === 'income' ? acc + amount : acc - amount;
        }, 0);
    };

    const calculateIncome = () => {
        return transactions
            .filter(t => t.type === 'income')
            .reduce((acc, curr) => acc + (Number(curr.amount) || 0), 0);
    };

    const calculateExpense = () => {
        return transactions
            .filter(t => t.type === 'expense')
            .reduce((acc, curr) => acc + (Number(curr.amount) || 0), 0);
    };

    return {
        transactions,
        addTransaction,
        updateTransaction,
        deleteTransaction,
        calculateTotal,
        calculateIncome,
        calculateExpense,
    };
};
