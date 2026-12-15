require 'rails_helper'

RSpec.describe 'OmniAuth CAS callback', type: :request do
  context 'without valid credentials' do
    describe '#cas' do
      before do
        allow(User).to receive(:from_cas).and_return(user)
        OmniAuth.config.test_mode = true
        OmniAuth.config.mock_auth[:cas] = :invalid_credentials
        
        # OmniAuth::AuthHash.new(
        #   provider: nil,
        #   uid: nil,
        #   username: nil,
        #   email: nil
        # )
      end

      after { OmniAuth.config.test_mode = false }

      context 'failed authentication' do
        let(:user) { instance_double(User, { persisted?: false }) }

        it 'alerts the user on failure' do
          get '/auth/cas/callback'
          expect(response).to redirect_to(root_path)
          expect(flash.notice).to eq('You are not authorized to manage this application')
        end
      end
    end
  end

  context 'with valid credentials' do
    before do
      allow(User).to receive(:from_cas).and_return(user)
      OmniAuth.config.test_mode = true
      OmniAuth.config.mock_auth[:cas] = OmniAuth::AuthHash.new(
        provider: 'cas',
        uid: 'admin123',
        username: 'admin123',
        email: 'admin123@princeton.edu'
      )
    end

    after { OmniAuth.config.test_mode = false }

    context 'failed authentication' do
      let(:user) { instance_double(User, { persisted?: false }) }

      it 'allows a valid admin to login' do
        get '/auth/cas/callback'
        expect(response).to redirect_to(root_path)
        follow_redirect!
        expect(session[:omniauth]['uid']).to be_present
      end
    end
  end
end
