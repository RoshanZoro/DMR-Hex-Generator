use std::cell::Cell;
use std::marker::PhantomData;

use region::Protection;
use zeroize::Zeroize;

use crate::platform;

pub const SLOT: usize = 32;

// Windows drops the working-set lock when a page is set to PAGE_NOACCESS, so
// there the sealed key page rests read-only; Linux keeps mlock across mprotect.
const IDLE: Protection = if cfg!(windows) { Protection::READ } else { Protection::NONE };

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Seal {
    /// CryptProtectMemory: the key lives in the kernel.
    Os,
    /// AES-256 keystream under a session key kept on its own guarded page.
    Masked,
}

/// Key store on its own pages: locked in RAM, excluded from crash dumps,
/// fenced by no-access guard pages, writable only while a key is in use, and
/// each slot sealed at rest.
pub struct KeyMemory {
    // Declared first so it unlocks before `_alloc` frees the pages.
    _lock: Option<region::LockGuard>,
    _alloc: region::Allocation,
    data: *mut u8,
    data_len: usize,
    mask: *mut u8,
    slots: usize,
    depth: Cell<u32>,
    pub locked: bool,
    pub seal: Seal,
    pub dump_excluded: bool,
    _not_sync: PhantomData<*const ()>,
}

impl KeyMemory {
    pub fn new(slots: usize) -> Result<Self, String> {
        let page = region::page::size();
        let data_len = (slots * SLOT).div_ceil(page) * page;
        let guarded = data_len + page;
        let mut alloc = region::alloc(guarded + 2 * page, Protection::READ_WRITE).map_err(|e| format!("allocation failed: {e}"))?;
        let data = unsafe { alloc.as_mut_ptr::<u8>().add(page) };
        let mask = unsafe { data.add(data_len) };
        unsafe {
            std::ptr::write_bytes(data, 0, guarded);
            region::protect(alloc.as_ptr::<u8>(), page, Protection::NONE).map_err(|e| e.to_string())?;
            region::protect(data.add(guarded) as *const u8, page, Protection::NONE).map_err(|e| e.to_string())?;
        }
        let lock = region::lock(data as *const u8, guarded).ok();
        let dump_excluded = platform::exclude_from_dumps(data, guarded);
        let seal = if platform::sealing_available() { Seal::Os } else { Seal::Masked };
        if seal == Seal::Masked {
            crate::crypto::fill_random(unsafe { std::slice::from_raw_parts_mut(mask, 32) })?;
        }
        let mem = KeyMemory {
            locked: lock.is_some(),
            _lock: lock,
            _alloc: alloc,
            data,
            data_len,
            mask,
            slots,
            depth: Cell::new(1),
            seal,
            dump_excluded,
            _not_sync: PhantomData,
        };
        mem.close();
        Ok(mem)
    }

    pub fn capacity(&self) -> usize {
        self.slots
    }

    fn base(&self) -> *mut u8 {
        self.data
    }

    fn set(&self, prot: Protection) {
        unsafe { region::protect(self.data as *const u8, self.data_len + region::page::size(), prot) }
            .expect("key memory: cannot change protection");
    }

    fn open(&self) {
        if self.depth.get() == 0 {
            self.set(Protection::READ_WRITE);
        }
        self.depth.set(self.depth.get() + 1);
    }

    fn close(&self) {
        let d = self.depth.get().saturating_sub(1);
        self.depth.set(d);
        if d == 0 {
            self.set(IDLE);
        }
    }

    fn xor_mask(&self, slot: usize, p: *mut u8) {
        use aes::cipher::{BlockEncrypt, KeyInit, generic_array::GenericArray};
        let key = unsafe { std::slice::from_raw_parts(self.mask, 32) };
        let cipher = aes::Aes256::new_from_slice(key).expect("mask key");
        for half in 0..2u64 {
            let mut block = [0u8; 16];
            block[..8].copy_from_slice(&(slot as u64).to_le_bytes());
            block[8..].copy_from_slice(&half.to_le_bytes());
            let mut b = GenericArray::from(block);
            cipher.encrypt_block(&mut b);
            for (i, k) in b.iter().enumerate() {
                unsafe { *p.add(half as usize * 16 + i) ^= k };
            }
            b.as_mut_slice().zeroize();
        }
    }

    fn seal_slot(&self, slot: usize, p: *mut u8) {
        match self.seal {
            Seal::Os => platform::seal(p, SLOT),
            Seal::Masked => self.xor_mask(slot, p),
        }
    }

    fn unseal_slot(&self, slot: usize, p: *mut u8) {
        match self.seal {
            Seal::Os => platform::unseal(p, SLOT),
            Seal::Masked => self.xor_mask(slot, p),
        }
    }

    fn slot_ptr(&self, slot: usize) -> *mut u8 {
        assert!(slot < self.slots, "key slot out of range");
        unsafe { self.base().add(slot * SLOT) }
    }

    /// Fill a slot; the closure sees a zeroed buffer.
    pub fn write<R>(&self, slot: usize, f: impl FnOnce(&mut [u8; SLOT]) -> R) -> R {
        self.open();
        let p = self.slot_ptr(slot);
        let buf = unsafe { &mut *(p as *mut [u8; SLOT]) };
        buf.fill(0);
        let r = f(buf);
        self.seal_slot(slot, p);
        self.close();
        r
    }

    pub fn read<R>(&self, slot: usize, f: impl FnOnce(&[u8; SLOT]) -> R) -> R {
        self.open();
        let p = self.slot_ptr(slot);
        self.unseal_slot(slot, p);
        let r = f(unsafe { &*(p as *const [u8; SLOT]) });
        self.seal_slot(slot, p);
        self.close();
        r
    }

    pub fn wipe(&self, slot: usize) {
        self.open();
        let p = self.slot_ptr(slot);
        for i in 0..SLOT {
            unsafe { std::ptr::write_volatile(p.add(i), 0) };
        }
        self.close();
    }

    pub fn wipe_all(&self) {
        self.open();
        let p = self.base();
        for i in 0..self.data_len {
            unsafe { std::ptr::write_volatile(p.add(i), 0) };
        }
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
        self.close();
    }
}

impl Drop for KeyMemory {
    fn drop(&mut self) {
        self.wipe_all();
        self.set(Protection::READ_WRITE);
        for i in 0..32 {
            unsafe { std::ptr::write_volatile(self.mask.add(i), 0) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_wipe() {
        let v = KeyMemory::new(4).unwrap();
        v.write(2, |b| b[..4].copy_from_slice(&[1, 2, 3, 4]));
        assert_eq!(v.read(2, |b| b[..4].to_vec()), vec![1, 2, 3, 4]);
        v.write(3, |b| b[0] = 9);
        v.read(2, |a| v.read(3, |b| assert_eq!((a[0], b[0]), (1, 9))));
        v.wipe(2);
    }

    #[test]
    fn sealed_at_rest() {
        let v = KeyMemory::new(2).unwrap();
        v.write(1, |b| b.copy_from_slice(&[0x5A; SLOT]));
        v.open();
        let raw = unsafe { std::slice::from_raw_parts(v.slot_ptr(1), SLOT).to_vec() };
        v.close();
        assert_ne!(raw, vec![0x5A; SLOT]);
        assert!(v.read(1, |b| b.iter().all(|&x| x == 0x5A)));
    }
}
