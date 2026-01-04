import React from 'react';
import { BANGLA } from '../utils/constants';
import { TrendingUp, TrendingDown, Wallet } from 'lucide-react';
import { motion } from 'framer-motion';

const Dashboard = ({ total, income, expense, title }) => {
    return (
        <div className="animate-slide-up">
            <motion.div
                className="glass-card"
                initial={{ opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.5 }}
            >
                <div style={{ display: 'flex', alignItems: 'center', gap: '10px', marginBottom: '10px' }}>
                    <Wallet size={20} color="var(--primary-green)" />
                    <span style={{ color: 'var(--text-gray)', fontSize: '0.9rem' }}>{title || BANGLA.BALANCE}</span>
                </div>
                <h1 style={{ fontSize: '2.5rem', fontWeight: 'bold', color: 'var(--primary-green)' }}>
                    {BANGLA.CURRENCY} {total.toLocaleString()}
                </h1>
            </motion.div>

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1rem' }}>
                <motion.div
                    className="glass-card"
                    initial={{ opacity: 0, x: -20 }}
                    animate={{ opacity: 1, x: 0 }}
                    transition={{ duration: 0.5, delay: 0.1 }}
                    style={{ marginBottom: 0 }}
                >
                    <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '5px' }}>
                        <TrendingUp size={16} color="var(--income-green)" />
                        <span style={{ fontSize: '0.8rem', color: 'var(--text-gray)' }}>{BANGLA.INCOME}</span>
                    </div>
                    <h2 style={{ color: 'var(--income-green)' }}>{BANGLA.CURRENCY} {income.toLocaleString()}</h2>
                </motion.div>

                <motion.div
                    className="glass-card"
                    initial={{ opacity: 0, x: 20 }}
                    animate={{ opacity: 1, x: 0 }}
                    transition={{ duration: 0.5, delay: 0.1 }}
                    style={{ marginBottom: 0 }}
                >
                    <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '5px' }}>
                        <TrendingDown size={16} color="var(--expense-red)" />
                        <span style={{ fontSize: '0.8rem', color: 'var(--text-gray)' }}>{BANGLA.EXPENSE}</span>
                    </div>
                    <h2 style={{ color: 'var(--expense-red)' }}>{BANGLA.CURRENCY} {expense.toLocaleString()}</h2>
                </motion.div>
            </div>
        </div>
    );
};

export default Dashboard;
