import React, { useState, useMemo } from 'react';
import { useTransactions } from './hooks/useTransactions';
import Dashboard from './components/Dashboard';
import History from './components/History';
import AddTransaction from './components/AddTransaction';
import CustomDropdown from './components/CustomDropdown';
import { BANGLA, MONTHS, CATEGORIES } from './utils/constants';
import { Plus, Search } from 'lucide-react';
import { AnimatePresence } from 'framer-motion';
import { format, isValid } from 'date-fns';
import { bn } from 'date-fns/locale';

function App() {
  const { transactions, addTransaction, updateTransaction, deleteTransaction } = useTransactions();
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [editingTransaction, setEditingTransaction] = useState(null);
  const [searchTerm, setSearchTerm] = useState('');
  const [selectedMonth, setSelectedMonth] = useState(new Date().getMonth());
  const [selectedYear, setSelectedYear] = useState(new Date().getFullYear());
  const [selectedCategory, setSelectedCategory] = useState('all');

  const handleEdit = (transaction) => {
    setEditingTransaction(transaction);
    setIsModalOpen(true);
  };

  const closeModal = () => {
    setIsModalOpen(false);
    setEditingTransaction(null);
  };

  // Filter transactions for calculations (Current Month Only)
  const currentMonthTransactions = useMemo(() => {
    return transactions.filter(t => {
      try {
        const d = new Date(t.date);
        if (!isValid(d)) return false;
        return d.getMonth() === selectedMonth && d.getFullYear() === selectedYear;
      } catch (e) {
        return false;
      }
    });
  }, [transactions, selectedMonth, selectedYear]);

  // Totals for Dashboard
  const totals = useMemo(() => {
    return currentMonthTransactions.reduce((acc, curr) => {
      const amount = Number(curr.amount) || 0;
      if (curr.type === 'income') acc.income += amount;
      else acc.expense += amount;
      acc.total = acc.income - acc.expense;
      return acc;
    }, { income: 0, expense: 0, total: 0 });
  }, [currentMonthTransactions]);

  // Filtered transactions for History (Month + Category + Search)
  const filteredTransactions = useMemo(() => {
    const searchStr = searchTerm.toLowerCase();
    return currentMonthTransactions.filter(t => {
      try {
        const matchesCategory = selectedCategory === 'all' || t.category === selectedCategory;
        const d = new Date(t.date);
        const dateStr = isValid(d) ? format(d, 'dd MMMM yyyy', { locale: bn }).toLowerCase() : '';
        const typeStr = (t.type === 'income' ? BANGLA.INCOME : BANGLA.EXPENSE).toLowerCase();

        const matchesSearch =
          (t.description || '').toLowerCase().includes(searchStr) ||
          (t.category || '').toLowerCase().includes(searchStr) ||
          (t.amount || '').toString().includes(searchStr) ||
          dateStr.includes(searchStr) ||
          typeStr.includes(searchStr);

        return matchesCategory && matchesSearch;
      } catch (e) {
        return false;
      }
    });
  }, [currentMonthTransactions, searchTerm, selectedCategory]);

  const monthOptions = MONTHS.map((m, idx) => ({ value: idx, label: m }));
  const categoryOptions = [
    { value: 'all', label: BANGLA.ALL_CATEGORIES },
    ...CATEGORIES.map(cat => ({ value: cat.name, label: cat.name }))
  ];

  return (
    <div className="app-container">
      {/* Header */}
      <header style={{ padding: '1.5rem 0', display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div>
          <h1 style={{ fontSize: '1.5rem', fontWeight: 'bold', color: 'var(--primary-green)' }}>
            {BANGLA.APP_NAME}
          </h1>
          <p style={{ fontSize: '0.8rem', color: 'var(--text-gray)' }}>{MONTHS[selectedMonth]}, {selectedYear}</p>
        </div>
        <div style={{ padding: '5px 12px', background: 'var(--primary-green-dim)', borderRadius: '20px', border: '1px solid var(--primary-green)', color: 'var(--primary-green)', fontSize: '0.8rem' }}>
          অনলাইন
        </div>
      </header>

      {/* Filters Row 1: Search */}
      <div style={{ marginBottom: '1rem', position: 'relative' }}>
        <Search size={16} style={{ position: 'absolute', left: '12px', top: '50%', transform: 'translateY(-50%)', color: 'var(--text-gray)' }} />
        <input
          type="text"
          placeholder={BANGLA.SEARCH_PLACEHOLDER}
          className="input-field"
          style={{ marginBottom: 0, paddingLeft: '35px', width: '100%' }}
          value={searchTerm}
          onChange={(e) => setSearchTerm(e.target.value)}
        />
      </div>

      {/* Filters Row 2: Month & Category */}
      <div style={{ marginBottom: '1.5rem', display: 'flex', gap: '8px' }}>
        <CustomDropdown
          options={monthOptions}
          value={selectedMonth}
          onChange={setSelectedMonth}
          style={{ flex: 1 }}
        />

        <CustomDropdown
          options={categoryOptions}
          value={selectedCategory}
          onChange={setSelectedCategory}
          style={{ flex: 1 }}
        />
      </div>

      {/* Main Content */}
      <main>
        <Dashboard
          total={totals.total}
          income={totals.income}
          expense={totals.expense}
          title={BANGLA.CURRENT_MONTH_ONLY}
        />

        <History
          transactions={filteredTransactions}
          onDelete={deleteTransaction}
          onEdit={handleEdit}
        />
      </main>

      {/* Floating Action Button */}
      <button
        className="btn-primary"
        style={{
          position: 'fixed',
          bottom: '2rem',
          right: '2rem',
          width: '60px',
          height: '60px',
          borderRadius: '50%',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          boxShadow: '0 0 20px var(--primary-green-dim)',
          zIndex: 1001
        }}
        onClick={() => setIsModalOpen(true)}
      >
        <Plus size={30} />
      </button>

      {/* Add/Edit Transaction Modal */}
      <AnimatePresence>
        {isModalOpen && (
          <>
            <div
              style={{
                position: 'fixed',
                top: 0,
                left: 0,
                right: 0,
                bottom: 0,
                background: 'rgba(0,0,0,0.7)',
                backdropFilter: 'blur(5px)',
                zIndex: 1999
              }}
              onClick={closeModal}
            />
            <AddTransaction
              onAdd={addTransaction}
              onUpdate={updateTransaction}
              onClose={closeModal}
              editData={editingTransaction}
            />
          </>
        )}
      </AnimatePresence>
    </div>
  );
}

export default App;
