import React from 'react';
import { BANGLA } from '../utils/constants';
import { Trash2, Calendar, Edit2 } from 'lucide-react';
import { format, isValid } from 'date-fns';
import { bn } from 'date-fns/locale';
import { motion } from 'framer-motion';

const History = ({ transactions, onDelete, onEdit }) => {
    const formatDate = (dateValue) => {
        try {
            const d = new Date(dateValue);
            return isValid(d) ? format(d, 'dd MMMM, yyyy', { locale: bn }) : '---';
        } catch (e) {
            return '---';
        }
    };

    return (
        <div className="animate-slide-up" style={{ marginTop: '2rem' }}>
            <h3 style={{ marginBottom: '1rem', fontSize: '1.1rem', color: 'var(--text-gray)' }}>{BANGLA.HISTORY}</h3>

            {transactions.length === 0 ? (
                <div className="glass-card" style={{ textAlign: 'center', color: 'var(--text-gray)' }}>
                    {BANGLA.EMPTY_HISTORY}
                </div>
            ) : (
                transactions.map((t, index) => (
                    <motion.div
                        key={t.id}
                        className="glass-card"
                        initial={{ opacity: 0, x: -20 }}
                        animate={{ opacity: 1, x: 0 }}
                        transition={{ delay: index * 0.05 }}
                        style={{
                            display: 'flex',
                            justifyContent: 'space-between',
                            alignItems: 'center',
                            padding: '1rem'
                        }}
                    >
                        <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
                            <div style={{
                                width: '40px',
                                height: '40px',
                                borderRadius: '10px',
                                background: t.type === 'income' ? 'rgba(0, 230, 118, 0.1)' : 'rgba(255, 77, 77, 0.1)',
                                display: 'flex',
                                alignItems: 'center',
                                justifyContent: 'center',
                                color: t.type === 'income' ? 'var(--income-green)' : 'var(--expense-red)',
                                fontWeight: 'bold'
                            }}>
                                {(t.category || '?')[0]}
                            </div>
                            <div>
                                <h4 style={{ fontSize: '1rem' }}>{t.description || t.category}</h4>
                                <div style={{ display: 'flex', alignItems: 'center', gap: '4px', color: 'var(--text-gray)', fontSize: '0.75rem' }}>
                                    <Calendar size={12} />
                                    {formatDate(t.date)}
                                </div>
                            </div>
                        </div>

                        <div style={{ display: 'flex', alignItems: 'center', gap: '15px' }}>
                            <span style={{
                                fontWeight: 'bold',
                                color: t.type === 'income' ? 'var(--income-green)' : 'var(--expense-red)'
                            }}>
                                {t.type === 'income' ? '+' : '-'}{BANGLA.CURRENCY} {t.amount}
                            </span>
                            <div style={{ display: 'flex', gap: '10px' }}>
                                <Edit2
                                    size={18}
                                    color="#444"
                                    onClick={() => onEdit(t)}
                                    style={{ cursor: 'pointer' }}
                                    onMouseOver={(e) => e.target.style.color = 'var(--primary-green)'}
                                    onMouseOut={(e) => e.target.style.color = '#444'}
                                />
                                <Trash2
                                    size={18}
                                    color="#444"
                                    onClick={() => onDelete(t.id)}
                                    style={{ cursor: 'pointer' }}
                                    onMouseOver={(e) => e.target.style.color = 'var(--expense-red)'}
                                    onMouseOut={(e) => e.target.style.color = '#444'}
                                />
                            </div>
                        </div>
                    </motion.div>
                ))
            )}
        </div>
    );
};

export default History;
