import React, { useState, useRef, useEffect } from 'react';
import { ChevronDown } from 'lucide-react';
import { motion, AnimatePresence } from 'framer-motion';

const CustomDropdown = ({ options, value, onChange, placeholder, style }) => {
    const [isOpen, setIsOpen] = useState(false);
    const dropdownRef = useRef(null);

    useEffect(() => {
        const handleClickOutside = (event) => {
            if (dropdownRef.current && !dropdownRef.current.contains(event.target)) {
                setIsOpen(false);
            }
        };
        document.addEventListener('mousedown', handleClickOutside);
        return () => document.removeEventListener('mousedown', handleClickOutside);
    }, []);

    const selectedOption = options.find(opt =>
        typeof opt === 'string' ? opt === value : opt.value === value
    );

    const displayValue = selectedOption
        ? (typeof selectedOption === 'string' ? selectedOption : selectedOption.label)
        : placeholder;

    return (
        <div ref={dropdownRef} style={{ position: 'relative', ...style }}>
            <div
                className="input-field"
                style={{
                    marginBottom: 0,
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                    cursor: 'pointer',
                    paddingRight: '12px'
                }}
                onClick={() => setIsOpen(!isOpen)}
            >
                <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {displayValue}
                </span>
                <motion.div
                    animate={{ rotate: isOpen ? 180 : 0 }}
                    transition={{ duration: 0.2 }}
                >
                    <ChevronDown size={18} color="var(--primary-green)" />
                </motion.div>
            </div>

            <AnimatePresence>
                {isOpen && (
                    <motion.ul
                        initial={{ opacity: 0, y: -10 }}
                        animate={{ opacity: 1, y: 5 }}
                        exit={{ opacity: 0, y: -10 }}
                        style={{
                            position: 'absolute',
                            top: '100%',
                            left: 0,
                            right: 0,
                            background: 'var(--bg-card)',
                            border: '1px solid var(--border-color)',
                            borderRadius: '12px',
                            padding: '5px',
                            margin: 0,
                            listStyle: 'none',
                            zIndex: 3000,
                            maxHeight: '200px',
                            overflowY: 'auto',
                            boxShadow: '0 10px 25px rgba(0,0,0,0.5)',
                            backdropFilter: 'blur(10px)'
                        }}
                    >
                        {options.map((opt, idx) => {
                            const optValue = typeof opt === 'string' ? opt : opt.value;
                            const optLabel = typeof opt === 'string' ? opt : opt.label;
                            const isSelected = optValue === value;

                            return (
                                <li
                                    key={idx}
                                    style={{
                                        padding: '10px 15px',
                                        borderRadius: '8px',
                                        cursor: 'pointer',
                                        background: isSelected ? 'var(--primary-green-dim)' : 'transparent',
                                        color: isSelected ? 'var(--primary-green)' : 'var(--text-white)',
                                        fontSize: '0.9rem',
                                        transition: 'all 0.2s ease'
                                    }}
                                    onClick={() => {
                                        onChange(optValue);
                                        setIsOpen(false);
                                    }}
                                    onMouseOver={(e) => {
                                        if (!isSelected) e.currentTarget.style.background = 'rgba(255,255,255,0.05)';
                                    }}
                                    onMouseOut={(e) => {
                                        if (!isSelected) e.currentTarget.style.background = 'transparent';
                                    }}
                                >
                                    {optLabel}
                                </li>
                            );
                        })}
                    </motion.ul>
                )}
            </AnimatePresence>
        </div>
    );
};

export default CustomDropdown;
