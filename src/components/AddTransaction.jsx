import React, { useState, useEffect } from 'react';
import { BANGLA, CATEGORIES } from '../utils/constants';
import CustomDropdown from './CustomDropdown';
import { X } from 'lucide-react';
import { motion } from 'framer-motion';

const AddTransaction = ({ onAdd, onUpdate, onClose, editData }) => {
    const [formData, setFormData] = useState({
        amount: '',
        description: '',
        category: CATEGORIES[0].name,
        type: 'expense',
    });

    useEffect(() => {
        if (editData) {
            setFormData({
                amount: editData.amount,
                description: editData.description || '',
                category: editData.category,
                type: editData.type,
            });
        }
    }, [editData]);

    const handleSubmit = (e) => {
        e.preventDefault();
        if (!formData.amount) return;

        if (editData) {
            onUpdate({
                ...editData,
                ...formData,
                amount: parseFloat(formData.amount),
            });
        } else {
            onAdd({
                ...formData,
                amount: parseFloat(formData.amount),
            });
        }
        onClose();
    };

    const categoryOptions = CATEGORIES.map(cat => ({ value: cat.name, label: cat.name }));

    return (
        <motion.div
            initial={{ opacity: 0, y: 100 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 100 }}
            className="glass-card"
            style={{
                position: 'fixed',
                bottom: 0,
                left: 0,
                right: 0,
                zIndex: 2000,
                margin: 0,
                borderRadius: '2rem 2rem 0 0',
                padding: '2rem',
                borderBottom: 'none',
                maxHeight: '90vh',
                overflowY: 'auto'
            }}
        >
            <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: '1.5rem' }}>
                <h2 style={{ fontSize: '1.2rem', color: 'var(--primary-green)' }}>
                    {editData ? BANGLA.EDIT_TRANSACTION : BANGLA.ADD_TRANSACTION}
                </h2>
                <X onClick={onClose} style={{ cursor: 'pointer' }} />
            </div>

            <form onSubmit={handleSubmit}>
                <div style={{ display: 'flex', gap: '10px', marginBottom: '1.5rem' }}>
                    <button
                        type="button"
                        className="btn-primary"
                        style={{
                            background: formData.type === 'expense' ? 'var(--expense-red)' : 'var(--bg-black)',
                            color: formData.type === 'expense' ? 'white' : 'var(--text-gray)',
                            border: formData.type === 'expense' ? 'none' : '1px solid var(--border-color)',
                            flex: 1
                        }}
                        onClick={() => setFormData({ ...formData, type: 'expense' })}
                    >
                        {BANGLA.EXPENSE}
                    </button>
                    <button
                        type="button"
                        className="btn-primary"
                        style={{
                            background: formData.type === 'income' ? 'var(--income-green)' : 'var(--bg-black)',
                            color: formData.type === 'income' ? 'white' : 'var(--text-gray)',
                            border: formData.type === 'income' ? 'none' : '1px solid var(--border-color)',
                            flex: 1
                        }}
                        onClick={() => setFormData({ ...formData, type: 'income' })}
                    >
                        {BANGLA.INCOME}
                    </button>
                </div>

                <label style={{ fontSize: '0.8rem', color: 'var(--text-gray)', marginBottom: '5px', display: 'block' }}>
                    {BANGLA.AMOUNT}
                </label>
                <input
                    type="number"
                    className="input-field"
                    placeholder="0.00"
                    value={formData.amount}
                    onChange={(e) => setFormData({ ...formData, amount: e.target.value })}
                    required
                />

                <label style={{ fontSize: '0.8rem', color: 'var(--text-gray)', marginBottom: '5px', display: 'block' }}>
                    {BANGLA.CATEGORY}
                </label>
                <CustomDropdown
                    options={categoryOptions}
                    value={formData.category}
                    onChange={(val) => setFormData({ ...formData, category: val })}
                    style={{ marginBottom: '1rem' }}
                />

                <label style={{ fontSize: '0.8rem', color: 'var(--text-gray)', marginBottom: '5px', display: 'block' }}>
                    {BANGLA.DESCRIPTION}
                </label>
                <input
                    type="text"
                    className="input-field"
                    placeholder="..."
                    value={formData.description}
                    onChange={(e) => setFormData({ ...formData, description: e.target.value })}
                />

                <button type="submit" className="btn-primary" style={{ marginTop: '1rem', padding: '1rem' }}>
                    {editData ? BANGLA.UPDATE_BTN : BANGLA.SAVE}
                </button>
            </form>
        </motion.div>
    );
};

export default AddTransaction;
