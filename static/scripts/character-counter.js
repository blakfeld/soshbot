// Character counter for multi-platform post creation
// Tracks character counts per platform and shows warnings

(function() {
    'use strict';

    // Channel info from server (set by template)
    let channelInfoMap = {};
    
    // Initialize character counter
    function initCharacterCounter() {
        // Get channel info from data attribute or global variable
        const channelInfoData = document.getElementById('channel-info-data');
        if (channelInfoData) {
            try {
                const channelInfo = JSON.parse(channelInfoData.textContent);
                channelInfo.forEach(ch => {
                    channelInfoMap[ch.id] = ch;
                });
            } catch (e) {
                console.error('Failed to parse channel info:', e);
            }
        }

        const captionTextarea = document.getElementById('caption');
        if (!captionTextarea) return;

        // Create character counter container
        const counterContainer = document.createElement('div');
        counterContainer.id = 'character-counter-container';
        counterContainer.className = 'mt-2';
        captionTextarea.parentElement.appendChild(counterContainer);

        // Update character counts when caption changes
        captionTextarea.addEventListener('input', updateCharacterCounts);
        
        // Update when channels are selected/deselected
        document.querySelectorAll('.channel-checkbox').forEach(checkbox => {
            checkbox.addEventListener('change', updateCharacterCounts);
        });

        // Initial update
        updateCharacterCounts();
    }

    function updateCharacterCounts() {
        const captionTextarea = document.getElementById('caption');
        if (!captionTextarea) return;

        const text = captionTextarea.value;
        const selectedChannels = getSelectedChannels();
        const container = document.getElementById('character-counter-container');
        
        if (!container) return;

        if (selectedChannels.length === 0) {
            container.innerHTML = '<small class="text-muted">Select channels to see character limits</small>';
            return;
        }

        let html = '<div class="character-counts">';
        
        selectedChannels.forEach(channelId => {
            const channelInfo = channelInfoMap[channelId];
            if (!channelInfo) return;

            const charCount = getCharacterCount(text, channelInfo.channel_type);
            const limit = channelInfo.character_limit;
            
            let statusClass = 'text-muted';
            let statusIcon = '';
            
            if (limit !== null && limit !== undefined) {
                const remaining = limit - charCount;
                if (remaining < 0) {
                    statusClass = 'text-danger';
                    statusIcon = '<i class="bi bi-exclamation-triangle-fill"></i> ';
                } else if (remaining < 20) {
                    statusClass = 'text-warning';
                    statusIcon = '<i class="bi bi-exclamation-circle"></i> ';
                } else {
                    statusClass = 'text-success';
                }
                
                html += `
                    <div class="d-flex justify-content-between align-items-center mb-1">
                        <span>
                            <i class="${channelInfo.icon} me-1"></i>
                            <strong>${escapeHtml(channelInfo.name)}</strong>
                        </span>
                        <span class="${statusClass}">
                            ${statusIcon}${charCount} / ${limit}
                            ${remaining < 0 ? ` (${Math.abs(remaining)} over)` : ` (${remaining} remaining)`}
                        </span>
                    </div>
                `;
            } else {
                html += `
                    <div class="d-flex justify-content-between align-items-center mb-1">
                        <span>
                            <i class="${channelInfo.icon} me-1"></i>
                            <strong>${escapeHtml(channelInfo.name)}</strong>
                        </span>
                        <span class="text-muted">
                            ${charCount} characters (no limit)
                        </span>
                    </div>
                `;
            }
        });

        html += '</div>';
        container.innerHTML = html;
    }

    function getSelectedChannels() {
        const checkboxes = document.querySelectorAll('.channel-checkbox:checked');
        return Array.from(checkboxes).map(cb => cb.value);
    }

    function getCharacterCount(text, channelType) {
        // For Bluesky, count graphemes (Unicode-aware)
        // For others, count characters
        if (channelType === 'Bluesky') {
            // Simple grapheme approximation - count Unicode code points
            // Note: This is an approximation. For exact grapheme counting,
            // we'd need a library like grapheme-splitter, but this is close enough for UI
            return Array.from(text).length;
        } else {
            return text.length;
        }
    }

    function escapeHtml(text) {
        const div = document.createElement('div');
        div.textContent = text;
        return div.innerHTML;
    }

    // Initialize when DOM is ready
    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', initCharacterCounter);
    } else {
        initCharacterCounter();
    }
})();

