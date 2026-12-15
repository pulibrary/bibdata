class User < ActiveRecord::Base

  def self.from_omniauth(omniauth_hash)
    User.where(provider: omniauth_hash['provider'], uid: omniauth_hash['uid']).first_or_create do |user|
      user.uid = omniauth_hash['uid']
      user.username = omniauth_hash['uid']
      user.email = "#{omniauth_hash['uid']}@princeton.edu"
      user.provider = omniauth_hash['provider']
    end
  end

  # Determines whether or not a given user is a catalog administrator
  # @return [TrueClass, FalseClass]
  def catalog_admin?
    netids = Rails.application.config.authz
    netids.include? uid
  end
end
